use super::{CONTROL, Opaque, Row, TABLE_CONTROL, capacity_bytes, check_spans, input_outer, output, reserve, span, union_bytes, write_rows};
use crate::{
    abi::{Contour, Handle, MAX_POINTS, Point},
    context::Context,
    ffi::{call, work, query::points, with_input},
    object::Object,
    status::{ARGUMENT, HANDLE, INTERNAL, LIMIT, Result, Status, kernel},
    views::ABSENT,
};
use cosmos_api::{CdtInput, ConvexInset, MeshDimension, bridge};
use std::ops::Range;

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Polygon {
    points: *const Point,
    rings: *const Contour,
    point_count: u32,
    ring_count: u32,
}

#[repr(C)]
pub(crate) struct MeshInfo {
    vertices: u64,
    edges: u64,
    triangles: u64,
    material_triangles: u64,
    dimension: i32,
    reserved: u32,
}

pub(crate) fn mesh_dimension(dimension: MeshDimension) -> i32 {
    match dimension {
        MeshDimension::Empty => -1,
        MeshDimension::Point => 0,
        MeshDimension::Line => 1,
        MeshDimension::Area => 2,
    }
}

/// Safety：有效独占上下文与完整可写的网格句柄。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_delaunay(ctx: *mut Opaque, sites: Handle, out: *mut Handle) -> Status {
    // Safety：只读借出已发布 P0 点集，完整网经审查发布后写入。
    unsafe { work(ctx, |context| {
        output(ctx, out)?;
        let object = context.get(sites)?;
        let Object::PointSet(points) = object else { return Err(HANDLE); };
        context.has_room()?;
        let mesh = bridge::delaunay(points, context.outer(object.borrowed(None)?, CONTROL)?, context.cancel()).map_err(kernel)?;
        out.write(context.publish_work(Object::Mesh(mesh), CONTROL)?);
        Ok(())
    }) }
}

/// Safety：独占上下文，Polygon 内的数组必须完整、已初始化，输出互斥。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_constrained_delaunay(ctx: *mut Opaque, polygon: Polygon, out: *mut Handle) -> Status {
    // Safety：同次验证地址和范围，成功构网才触及输出。
    unsafe { work(ctx, |context| {
        let spans = polygon_spans(polygon)?;
        check_spans(ctx, &[spans[0].clone(), spans[1].clone(), span(out, 1)?])?;
        context.has_room()?;
        let live = TABLE_CONTROL + union_bytes(spans);
        context.outer(0, live)?;
        let mesh = with_polygon(polygon, context, live, |value, holes| {
            let input = value.input(holes).ok_or(ARGUMENT)?;
            let outer = context.outer(0, live + value.tail(holes))?;
            bridge::constrained_delaunay(input, outer, context.cancel()).map_err(kernel)
        })?;
        out.write(context.publish_work(Object::Mesh(mesh), CONTROL)?);
        Ok(())
    }) }
}

/// Safety：独占上下文，两份多边形的输入只读且独立于输出。两侧允许共享只读源。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_minkowski(
    ctx: *mut Opaque, left: Polygon, right: Polygon, out: *mut Handle,
) -> Status {
    // Safety：两侧分别检查所有区间，即使另一侧为空。原始 C 数据并集计量。
    unsafe { work(ctx, |context| {
        let a = polygon_spans(left)?;
        let b = polygon_spans(right)?;
        let target = span(out, 1)?;
        check_spans(ctx, &[a[0].clone(), a[1].clone(), target.clone()])?;
        check_spans(ctx, &[b[0].clone(), b[1].clone(), target])?;
        context.has_room()?;
        let [a0, a1] = a;
        let [b0, b1] = b;
        let live = TABLE_CONTROL + union_bytes([a0, a1, b0, b1]);
        context.outer(0, live)?;
        let result = with_polygon(left, context, live, |a, a_holes| {
            with_polygon(right, context, live + a.held(a_holes), |b, b_holes| {
                let outer = context.outer(0, live + a.tail(a_holes) + b.tail(b_holes))?;
                bridge::minkowski([a.input(a_holes), b.input(b_holes)], outer, context.cancel()).map_err(kernel)
            })
        })?;
        out.write(context.publish_work(Object::Region(result), CONTROL)?);
        Ok(())
    }) }
}

macro_rules! convex {
    ($name:ident, [$($mode:ident)?], $make:expr) => {
        /// Safety：独占上下文、已初始化只读顶点和互斥输出。
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            ctx: *mut Opaque, vertices: *const Point, count: u32, radius: u32, $($mode: u32,)? out: *mut Handle,
        ) -> Status {
            // Safety：先验证并按原序建立 P0 点，所有计算完成且发布后才写输出。
            unsafe { work(ctx, |context| {
                let count = count as usize;
                if count > MAX_POINTS { return Err(LIMIT); }
                check_spans(ctx, &[span(vertices, count)?, span(out, 1)?])?;
                context.has_room()?;
                let object = with_input(vertices, count, |input| {
                    let live = TABLE_CONTROL + size_of_val(input) as u64;
                    let converted = points(context, input, live)?;
                    ($make)(&converted, radius, input_outer(context, live, &converted)?, context.cancel(), $($mode,)?)
                })?;
                out.write(context.publish_work(object, CONTROL)?);
                Ok(())
            }) }
        }
    };
}

convex!(cosmos_v1_convex_offset, [], |points: &[cosmos_api::Point], radius, outer, cancel| {
    bridge::convex_offset(points, radius, outer, cancel).map(Object::AlgebraicRegion).map_err(kernel)
});

convex!(cosmos_v1_convex_inset, [mode], |points: &[cosmos_api::Point], radius, outer, cancel, mode| {
    if mode > 1 { return Err(ARGUMENT); }
    Ok(match bridge::convex_inset(points, radius, mode == 0, outer, cancel).map_err(kernel)? {
        ConvexInset::Area(v) => Object::AlgebraicRegion(v),
        ConvexInset::Point(v) => Object::AlgebraicPoint(v),
        ConvexInset::Segment(v) => Object::AlgebraicSegment(v),
        _ => return Err(INTERNAL),
    })
});

/// Safety：独占上下文及可写网格描述。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_mesh_info(ctx: *mut Opaque, mesh: Handle, out: *mut MeshInfo) -> Status {
    // Safety：对象校验后一次复制完整概要。
    unsafe { call(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, CONTROL)?;
        let Object::Mesh(mesh) = context.get(mesh)? else { return Err(HANDLE); };
        out.write(MeshInfo { vertices: mesh.point_count() as u64, edges: mesh.edge_count() as u64,
            triangles: mesh.triangle_count() as u64, material_triangles: mesh.material_triangle_count() as u64,
            dimension: mesh_dimension(mesh.dimension()), reserved: 0 });
        Ok(())
    }) }
}

/// Safety：独占上下文及可写 count 条互斥记录。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_mesh_rows(
    ctx: *mut Opaque, mesh: Handle, table: u32, first: u64, count: u32, out: *mut Row,
) -> Status {
    // Safety：已发布的稳定索引只读，在完整批次受控暂存后复制。
    unsafe { call(ctx, |context| {
        let Object::Mesh(mesh) = context.get(mesh)? else { return Err(HANDLE); };
        let optional = |v: Option<u32>| v.map_or(ABSENT, u64::from);
        match table {
            0 => write_rows(ctx, context, first, count, mesh.point_count(), out, |index| {
                let point = mesh.point(index).ok_or(INTERNAL)?;
                let mut values = [ABSENT; 13];
                values[..2].copy_from_slice(&[i64::from(point.x()) as u64, i64::from(point.y()) as u64]);
                Ok(Row { values })
            }),
            1 => write_rows(ctx, context, first, count, mesh.edge_count(), out, |index| {
                let edge = mesh.edge(index).ok_or(INTERNAL)?;
                let mut values = [ABSENT; 13];
                values[..2].copy_from_slice(&edge.vertices.map(u64::from));
                values[2..4].copy_from_slice(&edge.triangles.map(optional));
                if let Some(c) = edge.constraint {
                    let reversed = mesh.edge_source_reversed(index).ok_or(INTERNAL)?;
                    values[4..8].copy_from_slice(&[u64::from(c.ring), u64::from(c.edge),
                        u64::from(c.material_left), u64::from(reversed)]);
                }
                Ok(Row { values })
            }),
            2 => write_rows(ctx, context, first, count, mesh.triangle_count(), out, |index| {
                let triangle = mesh.triangle(index).ok_or(INTERNAL)?;
                let mut values = [ABSENT; 13];
                values[..3].copy_from_slice(&triangle.vertices.map(u64::from));
                values[3..6].copy_from_slice(&triangle.edges.map(u64::from));
                for (side, neighbor) in triangle.neighbors.into_iter().enumerate() {
                    if let Some(neighbor) = neighbor {
                        values[6 + side] = u64::from(neighbor.triangle);
                        values[9 + side] = u64::from(neighbor.side);
                    }
                }
                values[12] = u64::from(triangle.material);
                Ok(Row { values })
            }),
            _ => Err(ARGUMENT),
        }
    }) }
}

struct Input {
    points: Vec<cosmos_api::Point>,
    outer_count: usize,
}

impl Input {
    fn input<'a>(&'a self, holes: &'a [&'a [cosmos_api::Point]]) -> Option<CdtInput<'a>> {
        (self.outer_count != 0).then(|| CdtInput { outer: &self.points[..self.outer_count], holes })
    }

    fn held(&self, holes: &Vec<&[cosmos_api::Point]>) -> u64 {
        capacity_bytes(&self.points) + capacity_bytes(holes)
    }

    fn tail(&self, holes: &Vec<&[cosmos_api::Point]>) -> u64 {
        self.held(holes) - (size_of_val(self.points.as_slice()) + size_of_val(holes.as_slice())) as u64
    }
}

fn polygon_spans(polygon: Polygon) -> Result<[Range<usize>; 2]> {
    Ok([span(polygon.points, polygon.point_count as usize)?, span(polygon.rings, polygon.ring_count as usize)?])
}

/// Safety：两个输入数组已验证地址与互斥范围，各有真实完整记录。
unsafe fn with_polygon<T>(
    polygon: Polygon, context: &Context, live: u64,
    use_input: impl FnOnce(&Input, &Vec<&[cosmos_api::Point]>) -> Result<T>,
) -> Result<T> {
    // Safety：借用覆盖本次回调，转换后不保留 C 地址。
    unsafe {
        with_input(polygon.points, polygon.point_count as usize, |raw| {
            with_input(polygon.rings, polygon.ring_count as usize, |rings| {
                let mut end = 0usize;
                for ring in rings {
                    context.check_cancel()?;
                    if ring.first as usize != end || ring.count < 3 { return Err(ARGUMENT); }
                    end = end.checked_add(ring.count as usize).ok_or(LIMIT)?;
                    if end > raw.len() { return Err(ARGUMENT); }
                }
                if end != raw.len() { return Err(ARGUMENT); }
                let value = Input {
                    points: points(context, raw, live)?,
                    outer_count: rings.first().map_or(0, |ring| ring.count as usize),
                };
                let mut holes = reserve(context, rings.len().saturating_sub(1), live + capacity_bytes(&value.points))?;
                for ring in rings.iter().skip(1) {
                    context.check_cancel()?;
                    let start = ring.first as usize;
                    holes.push(&value.points[start..start + ring.count as usize]);
                }
                use_input(&value, &holes)
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status::BUDGET;

    #[test]
    fn complete_polygon_budget_is_checked_before_invalid_ring() {
        let mut context = Context::new(0).unwrap();
        let points = [Point { x: 0, y: 0 }; 3];
        let rings = [Contour { first: 0, count: 2 }];
        let value = Polygon { points: points.as_ptr(), rings: rings.as_ptr(), point_count: 2, ring_count: 1 };
        let ctx = (&mut context as *mut Context).cast::<Opaque>();
        let mut out = 91;
        // Safety：所有数组真实存在。环的几何长度不合合同，只有通过准入才应读到。
        unsafe {
            let overlap = Polygon { points: points.as_ptr().add(1), ..value };
            assert_eq!(cosmos_v1_constrained_delaunay(ctx, value, &mut out), ARGUMENT);
            assert_eq!(cosmos_v1_minkowski(ctx, value, value, &mut out), ARGUMENT);
            context.leave_test_budget(TABLE_CONTROL + (size_of_val(&points) + size_of_val(&rings)) as u64 - 1);
            assert_eq!(cosmos_v1_minkowski(ctx, value, value, &mut out), ARGUMENT);
            assert_eq!(cosmos_v1_minkowski(ctx, value, overlap, &mut out), BUDGET);
        }
        assert_eq!(out, 91);

        let mut context = Context::new(0).unwrap();
        let ctx = (&mut context as *mut Context).cast::<Opaque>();
        context.leave_test_budget(TABLE_CONTROL + (size_of_val(&points[..2]) + size_of_val(&rings)) as u64 - 1);
        // Safety：同份两个只读数组仍存活，未借用第三个点。
        unsafe {
            assert_eq!(cosmos_v1_constrained_delaunay(ctx, value, &mut out), BUDGET);
            assert_eq!(cosmos_v1_minkowski(ctx, value, value, &mut out), BUDGET);
        }
        assert_eq!(out, 91);
    }
}
