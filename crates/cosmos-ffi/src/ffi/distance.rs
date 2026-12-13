mod offset;
mod ordinary;

use super::{CONTROL, Opaque, advanced::output, work};
use crate::{
    abi::Handle,
    context::Context,
    object::Object,
    parts::Parts,
    status::{ARGUMENT, HANDLE, RANGE, Result, Status, kernel},
};
use cosmos_api::{
    AlgebraicBoundaryPiece, AlgebraicBoundaryPieceView, AlgebraicDistanceGeometry as Geometry,
    AlgebraicNearestPoints, DistanceGeometry, NearestArc, bridge,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Operand {
    owner: Handle,
    index: u64,
    member: u64,
    kind: u32,
    end: u32,
}

impl Operand {
    fn legacy(owner: Handle, index: u64) -> Self {
        if index == u64::MAX {
            Self { owner, index: 0, member: 0, kind: 0, end: 0 }
        } else {
            Self { owner, index, member: 0, kind: 1, end: 0 }
        }
    }

    /// @brief SET 和 BOUNDARY 只属于通用净距。专用量测和旧整对象仍按原资格借用。
    /// @post 只借当前上下文内的活槽。分维对象按全部有效部分判空，形状维数不参与。
    /// @complexity O(1) 取得表及计数，不分配。释放或拆分前不得保留本次借用。
    fn borrow_metric(self, context: &Context) -> Result<(Geometry<'_>, bool)> {
        const SET: u32 = 6;
        const BOUNDARY: u32 = 7;
        if !matches!(self.kind, SET | BOUNDARY) { return self.borrow(context); }
        let owner = context.get(self.owner)?;
        if self.index != 0 || self.member != 0 || self.end != 0 { return Err(ARGUMENT); }
        if self.kind == BOUNDARY {
            // 只选已发布区域本身的真边界。完整交和内缩的其他维度须由调用方显式区分。
            return match owner {
                Object::Region(r) => Ok((Geometry::Boundary(r.into()), r.is_empty())),
                Object::AlgebraicRegion(r) => Ok((Geometry::Boundary(r.into()), r.is_empty())),
                _ => Err(HANDLE),
            };
        }
        match owner {
            Object::PointSet(v) => Ok((v.into(), v.is_empty())),
            Object::Parts(Parts::RegionIntersection(v)) => Ok((v.into(), v.is_empty())),
            Object::Parts(Parts::AlgebraicIntersection(v)) => Ok((v.into(), v.is_empty())),
            Object::Parts(Parts::WireIntersection(v)) => Ok((v.into(), v.is_empty())),
            Object::Parts(Parts::AlgebraicWireIntersection(v)) => Ok((v.into(), v.is_empty())),
            Object::ContactCurves(v) => Ok((v.into(), v.curve_count() == 0)),
            Object::IsolatedPoints(v) => Ok((v.into(), v.point_count() == 0)),
            Object::WireIsolatedPoints(v) => Ok((v.into(), v.point_count() == 0)),
            Object::ErosionCurves(v) => Ok((v.into(), v.is_empty())),
            Object::ErosionPoints(v) => Ok((v.into(), v.is_empty())),
            _ => owner.distance_operand(),
        }
    }

    fn borrow(self, context: &Context) -> Result<(Geometry<'_>, bool)> {
        let owner = context.get(self.owner)?;
        let index = self.index as usize;
        let member = self.member as usize;
        let end = self.end as usize;
        let point = match self.kind {
            0 if index == 0 && member == 0 && end == 0 => return owner.distance_operand(),
            1 if member == 0 && end == 0 && self.index != u64::MAX => return owner.distance_at(self.index),
            1 if member == 0 && end == 0 => return Err(RANGE),
            2 if end < 2 && member == 0 => edge_end(owner, index, end)?,
            3 if end == 0 => {
                let Object::Nearest(report) = owner else { return Err(HANDLE); };
                DistanceGeometry::RegionPoint(report.point(index, member).map_err(kernel)?).into()
            }
            4 if end < 2 => {
                let Object::Nearest(report) = owner else { return Err(HANDLE); };
                let NearestArc::Arc { start, end: finish } = report.arc(index, member).map_err(kernel)? else {
                    return Err(RANGE);
                };
                DistanceGeometry::RegionPoint([start, finish][end]).into()
            }
            5 if end < 2 => {
                let interval = match owner {
                    Object::Wire(v) => v.subinterval(index, member),
                    Object::Network(v) => v.subinterval(index, member),
                    _ => return Err(HANDLE),
                }.ok_or(RANGE)?;
                DistanceGeometry::WirePoint(interval.endpoints[end]).into()
            }
            _ => return Err(ARGUMENT),
        };
        Ok((point, false))
    }
}

fn edge_end(owner: &Object, index: usize, end: usize) -> Result<Geometry<'_>> {
    let id = match owner {
        Object::Region(v) => v.edge(index).ok_or(RANGE)?.endpoints[end],
        Object::Wire(v) => v.edge(index).ok_or(RANGE)?.endpoints[end],
        Object::Network(v) => v.edge(index).ok_or(RANGE)?.endpoints[end],
        Object::ContactCurves(v) => {
            return Ok(DistanceGeometry::RegionPoint(v.curve(index).ok_or(RANGE)?.endpoints[end]).into());
        }
        Object::AlgebraicRegion(v) => return algebraic_end(v.boundary_piece_view(index).ok_or(RANGE)?, end),
        Object::ErosionCurves(v) => return algebraic_end(v.piece(index).ok_or(RANGE)?, end),
        Object::AlgebraicSegment(v) if index == 0 => return Ok(Geometry::Point(v.endpoints()[end])),
        Object::AlgebraicSegment(_) => return Err(RANGE),
        _ => return Err(HANDLE),
    };
    owner.distance_at(id as u64).map(|(value, _)| value)
}

fn algebraic_end(piece: AlgebraicBoundaryPieceView<'_>, end: usize) -> Result<Geometry<'_>> {
    Ok(match piece {
        AlgebraicBoundaryPieceView::Compact(AlgebraicBoundaryPiece::Segment(value)) => Geometry::Point(value.endpoints()[end]),
        AlgebraicBoundaryPieceView::Compact(AlgebraicBoundaryPiece::Arc(value)) => Geometry::Point(value.endpoints()[end]),
        AlgebraicBoundaryPieceView::Segment(value) => Geometry::PointView(value.endpoints[end]),
        AlgebraicBoundaryPieceView::Arc(value) => Geometry::PointView(value.endpoints[end]),
        _ => return Err(RANGE),
    })
}

const DISTANCE_CONTROL: u64 = CONTROL + size_of::<([Operand; 4], [Geometry<'_>; 8])>() as u64;

/// Safety：C 头约定的有效独占上下文及可写输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_distance(ctx: *mut Opaque, a: Handle, b: Handle, out: *mut Handle) -> Status {
    // Safety：两个操作数按整份闭几何读取，沿用原句柄和输出前件。
    unsafe { cosmos_v1_distance_at(ctx, a, u64::MAX, b, u64::MAX, out) }
}

/// Safety：C 头约定的独占上下文及可写输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_distance_at(
    ctx: *mut Opaque, a: Handle, a_point: u64, b: Handle, b_point: u64, out: *mut Handle,
) -> Status {
    // Safety：旧索引映射为同一选择器，沿用原句柄及输出前件。
    unsafe { cosmos_v1_distance_between(ctx, Operand::legacy(a, a_point), Operand::legacy(b, b_point), out) }
}

/// @brief 精确重借已发布几何、点行或端点，保留原根和点对次序。
/// @complexity 两份选择器只读定位 O(1)，距离内核成本随闭几何及真值宽度增加。
/// Safety：独占上下文及可写互斥输出。两份选择器均借用至返回。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_distance_between(ctx: *mut Opaque, a: Operand, b: Operand, out: *mut Handle) -> Status {
    // Safety：只有在实际解析操作数并签发完整有序结果后才写。
    unsafe { work(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, DISTANCE_CONTROL)?;
        let (left, left_empty) = a.borrow_metric(context)?;
        let (right, right_empty) = b.borrow_metric(context)?;
        let result = if left_empty || right_empty {
            None
        } else {
            context.has_room()?;
            let outer = context.outer(bridge::distance_covered(left, right).map_err(kernel)?, DISTANCE_CONTROL)?;
            bridge::distance(left, right, outer, context.cancel()).map_err(kernel)?
        };
        let handle = match result {
            Some(result) => context.publish_work(Object::Distance(result), DISTANCE_CONTROL)?,
            None => { context.check_cancel()?; 0 },
        };
        out.write(handle);
        Ok(())
    }) }
}

/// Safety：C 头约定的有效独占上下文及可写输出。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_compare_distance(ctx: *mut Opaque, distance: Handle, threshold_nm: u64, out: *mut i32) -> Status {
    // Safety：校验输出，精确比较成功且通过最终裁决才写回。
    unsafe { work(ctx, |context| {
        output(ctx, out)?;
        context.outer(0, DISTANCE_CONTROL)?;
        let object = context.get(distance)?;
        let order = match object {
            Object::Distance(result) => {
                let covered = bridge::distance_allocation_bytes(result) + size_of::<AlgebraicNearestPoints>() as u64;
                bridge::compare_distance(result, threshold_nm, context.outer(covered, CONTROL)?, context.cancel())
            }
            Object::OffsetDistance(result) => {
                let outer = context.outer(object.borrowed(None)?, DISTANCE_CONTROL)?;
                bridge::compare_offset_distance(result, threshold_nm, outer, context.cancel())
            }
            Object::OrdinaryDistance(result) => {
                let outer = context.outer(object.borrowed(None)?, DISTANCE_CONTROL)?;
                result.distance_nm().compare_integer_nm_with_outer_control(threshold_nm, context.cancel(), outer)
            }
            _ => return Err(HANDLE),
        }.map_err(kernel)?;
        context.check_cancel()?;
        out.write(order as i32);
        Ok(())
    }) }
}
