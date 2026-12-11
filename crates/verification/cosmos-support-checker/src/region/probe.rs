use super::{
    Geometry,
    axis_query::{PairScratch, intersections},
    projection::{self, Projection},
};
use crate::{
    error::{observe, rejected, require},
};
use cosmos_foundation::Result;
use cosmos_intersection::{
    ArrangementFaces, FaceProbeEvidence, FragmentIntersectionComponent, FragmentIntersectionPoint,
    PrimitiveFragment, try_sort,
};
use cosmos_numeric::{QuadraticRef, RadicalRef, RationalRef};
use core::cmp::Ordering::{Equal, Greater, Less};

/// @brief 从已验证骨架核对各分量的隔离窗、好高度、首次命中与到达侧。
/// @pre `point_order` 是本批全部实际顶点的严格字典序。`links` 以分量编号索引。
/// @post 每个链接指向同一真实面的目标周期，或经完整排除后连接到 Omega。
/// @complexity E 子边、V 顶点、A 原子边、C 分量及 T 个闭盒树实际访问节点。
/// 广阶段排序 O((V+A+E)log(V+A+E+1)) 次精确比较，各分量查询及窄阶段 O(C log(V+A+1)+T) 次精确操作。
/// 除闭盒索引和坏高度表，每次只借一个探测见证及固定容量的单对幅值。
pub(super) fn verify(
    faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    point_order: &[u64],
    projection: &Projection<'_>,
    heights: &mut [u64],
    links: &mut [u64],
    reader: &mut [u32],
    pair: &mut PairScratch<'_>,
) -> Result<()> {
    let s = geom.skeleton;
    let cancel = geom.numbers.cancel;
    let Some(&minimum) = point_order.first() else {
        return Ok(());
    };
    let minimum = s
        .component_of_vertex(minimum as usize)
        .ok_or_else(rejected)?;
    let west = faces.probe(minimum, reader, cancel)?.ok_or_else(rejected)?;
    let [global_west, _] = west.start;
    let min_vertex = s.components()[minimum].leftmost_vertex;
    require(geom.against(min_vertex, 0, &global_west)? == Greater)?;
    let heights = height_keys(geom, heights)?;
    for (component, slot) in links.iter_mut().enumerate() {
        observe(cancel)?;
        let witness = faces
            .probe(component, reader, cancel)?
            .ok_or_else(rejected)?;
        isolate(geom, projection, component, &witness, pair)?;
        good_height(geom, heights, &witness.start[1])?;
        let next = first(geom, projection, component, &global_west, &witness, pair)?;
        *slot = next.unwrap_or(s.cycle_count()) as u64;
    }
    Ok(())
}

fn height_keys<'w>(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    keys: &'w mut [u64],
) -> Result<&'w [u64]> {
    let count = geom.skeleton.vertex_count();
    for (i, slot) in keys[..count].iter_mut().enumerate() {
        observe(geom.numbers.cancel)?;
        *slot = i as u64;
    }
    let mut used = count;
    for atom in 0..geom.skeleton.rotation().events().edge_count() {
        observe(geom.numbers.cancel)?;
        if matches!(geom.primitive(atom)?, PrimitiveFragment::Arc { .. }) {
            keys[used] = projection::extreme_key(geom, atom, false);
            keys[used + 1] = projection::extreme_key(geom, atom, true);
            used += 2;
        }
    }
    let keys = &mut keys[..used];
    try_sort(keys, |&a, &b| {
        observe(geom.numbers.cancel)?;
        projection::bound_ordering(geom, 1, a, b)
    })?;
    Ok(keys)
}

fn good_height(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    keys: &[u64],
    height: &RationalRef<'_, '_>,
) -> Result<()> {
    let (mut left, mut right) = (0, keys.len());
    while left < right {
        observe(geom.numbers.cancel)?;
        let middle = left + (right - left) / 2;
        match projection::against(geom, 1, keys[middle], rational(height))? {
            Less => left = middle + 1,
            Greater => right = middle,
            Equal => return Err(rejected()),
        }
    }
    // 水平直线载体的高度已由其实际片段的任一顶点登记。
    Ok(())
}

fn isolate(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    index: &Projection<'_>,
    component: usize,
    witness: &FaceProbeEvidence<'_>,
    pair: &mut PairScratch<'_>,
) -> Result<()> {
    let [left, right] = &witness.x_bounds;
    let [bottom, top] = &witness.y_bounds;
    let [a, y] = &witness.start;
    let vertex = geom.skeleton.components()[component].leftmost_vertex;
    require(
        geom.numbers
            .predicates
            .scalars(rational(left), rational(a))?
            == Less,
    )?;
    require(geom.against(vertex, 0, a)? == Greater && geom.against(vertex, 0, right)? == Less)?;
    require(geom.against(vertex, 1, bottom)? == Greater && geom.against(vertex, 1, top)? == Less)?;
    require(
        geom.numbers
            .predicates
            .scalars(rational(bottom), rational(y))?
            == Less
            && geom
                .numbers
                .predicates
                .scalars(rational(y), rational(top))?
                == Less,
    )?;
    let window = [
        [rational(left), rational(right)],
        [rational(bottom), rational(top)],
    ];
    index.visit(geom, window, |edge, geom| {
        let row = geom.half(2 * edge)?;
        if geom
            .skeleton
            .component_of_vertex(row.endpoints[0])
            .ok_or_else(rejected)?
            == component
        {
            return Ok(());
        }
        // 不含端点仍可能穿过矩形或仅触及边角。四条闭边须全部无交。
        for id in row.endpoints {
            let in_x = geom.against(id, 0, left)? != Less && geom.against(id, 0, right)? != Greater;
            let in_y = geom.against(id, 1, bottom)? != Less && geom.against(id, 1, top)? != Greater;
            require(!(in_x && in_y))?;
        }
        for (axis, constant, ends) in [
            (0, left, [bottom, top]),
            (0, right, [bottom, top]),
            (1, bottom, [left, right]),
            (1, top, [left, right]),
        ] {
            intersections(geom, edge, axis, constant, ends, pair, |_, _| {
                Err(rejected())
            })?;
        }
        Ok(())
    })
}

pub(super) fn rational<'a, 'n, 'd>(value: &'a RationalRef<'n, 'd>) -> RadicalRef<'a, 'n, 'd> {
    (&QuadraticRef::rational(value)).into()
}

fn first(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    index: &Projection<'_>,
    component: usize,
    west: &RationalRef<'_, '_>,
    witness: &FaceProbeEvidence<'_>,
    pair: &mut PairScratch<'_>,
) -> Result<Option<usize>> {
    let [start, height] = &witness.start;
    let reported = witness.hit.as_ref();
    if geom
        .numbers
        .predicates
        .scalars(rational(start), rational(west))?
        != Greater
    {
        require(reported.is_none())?;
        return Ok(None);
    }
    let comparison = reported.map(|hit| hit.x()).transpose()?;
    if let Some(x) = comparison {
        require(
            geom.numbers.predicates.scalars(rational(west), x)? == Less
                && geom.numbers.predicates.scalars(x, rational(start))? == Less,
        )?;
    }
    let window = [
        [comparison.unwrap_or(rational(west)), rational(start)],
        [rational(height), rational(height)],
    ];
    let mut found = None;
    index.visit(geom, window, |edge, geom| {
        intersections(
            geom,
            edge,
            1,
            height,
            [west, start],
            pair,
            |candidate, geom| {
                let FragmentIntersectionComponent::Point(point) = candidate else {
                    return Err(rejected());
                };
                let actual = point.radical(0)?;
                let Some(reported) = reported else {
                    return Err(rejected());
                };
                match geom
                    .numbers
                    .predicates
                    .scalars(actual, comparison.ok_or_else(rejected)?)?
                {
                    Less => return Ok(()),
                    Greater => return Err(rejected()),
                    Equal => require(found.is_none())?,
                }
                let side = arrivals(geom, &point, edge)?;
                let row = geom.half(side)?;
                let target = geom
                    .skeleton
                    .component_of_vertex(row.endpoints[0])
                    .ok_or_else(rejected)?;
                require(
                    target != component
                        && side == reported.arrival_half
                        && target == reported.target_component
                        && row.left_cycle == reported.target_cycle,
                )?;
                found = Some(row.left_cycle);
                Ok(())
            },
        )
    })?;
    require(found.is_some() == reported.is_some())?;
    Ok(found)
}

fn arrivals(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    p: &FragmentIntersectionPoint<'_, '_, '_, '_, '_>,
    edge: usize,
) -> Result<usize> {
    let row = geom.half(2 * edge)?;
    // 由命中点到起点是东向，左侧当且仅当有向切向纵分量为负。
    let sign = match geom.primitive(row.atom)? {
        PrimitiveFragment::Segment { .. } => geom.axis(row.endpoints[1], row.endpoints[0], 1)?,
        PrimitiveFragment::Arc { circle, .. } => {
            geom.numbers.predicates.scalars(p.radical(0)?, rational(circle.h))?
        }
    };
    require(sign != Equal)?;
    Ok(2 * edge + usize::from(sign == Greater))
}
