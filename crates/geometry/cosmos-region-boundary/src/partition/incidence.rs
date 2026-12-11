use super::geometry::{carrier, carrier_source};
use crate::{
    ArrangementRegionBoundary,
    storage::{UNSET, index, invariant_error, observe, slot},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    ArrangementComponents, CanonicalCarrier, RationalCircleInput, SourceDirection,
    SupportPredicates, try_sort,
};
use core::cmp::Ordering::{self, Equal, Greater, Less};

const ORDINARY: u64 = UNSET - 1;
pub(super) const REQUIRED: u64 = UNSET - 2;

struct Germ {
    vertex: usize,
    carrier: usize,
    direction: SourceDirection,
}

impl Germ {
    fn read(skeleton: &ArrangementComponents<'_, '_, '_, '_>, half: u64) -> Result<Self> {
        let row = skeleton.half_edge(index(half)?).ok_or_else(invariant_error)?;
        Ok(Self {
            vertex: row.endpoints[0],
            carrier: carrier_source(skeleton, row.atom).ok_or_else(invariant_error)?,
            direction: row.direction,
        })
    }
}

fn carrier_order(
    skeleton: &ArrangementComponents<'_, '_, '_, '_>,
    a: usize,
    b: usize,
    predicates: &mut SupportPredicates<'_, '_>,
) -> Result<Ordering> {
    if a == b {
        return Ok(Equal);
    }
    predicates.carriers(
        carrier(skeleton, a).ok_or_else(invariant_error)?,
        carrier(skeleton, b).ok_or_else(invariant_error)?,
    )
}

/// 按真实载体和精确顶点号对全部结果分支分组。
/// 已检开边互不重叠，同载体同点最多一正一反。仅当一个点只在一组出现且有
/// 两支时，它的邻域才等于单一载体。被排除的排列边不参与判断。
pub(super) fn mark_vertices(
    boundary: &ArrangementRegionBoundary<'_, '_, '_, '_, '_, '_, '_, '_, '_>,
    marks: &mut [u64],
    germs: &mut [u64],
    predicates: &mut SupportPredicates<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let skeleton = boundary.checked().material().faces().components();
    for mark in marks.iter_mut() {
        observe(cancel)?;
        *mark = UNSET;
    }
    for (i, pair) in germs.as_chunks_mut::<2>().0.iter_mut().enumerate() {
        observe(cancel)?;
        let half = boundary.boundary_edge(i).ok_or_else(invariant_error)?.half_edge;
        *pair = [slot(half)?, slot(half ^ 1)?];
    }
    try_sort(germs, |&a, &b| {
        observe(cancel)?;
        let (left, right) = (Germ::read(skeleton, a)?, Germ::read(skeleton, b)?);
        Ok(carrier_order(skeleton, left.carrier, right.carrier, predicates)?
            .then_with(|| left.vertex.cmp(&right.vertex)))
    })?;

    let mut first = 0;
    while let Some(&half) = germs.get(first) {
        observe(cancel)?;
        let owner = Germ::read(skeleton, half)?.carrier;
        let mut end = first + 1;
        while let Some(&next) = germs.get(end) {
            observe(cancel)?;
            if carrier_order(skeleton, owner, Germ::read(skeleton, next)?.carrier, predicates)? != Equal {
                break;
            }
            end += 1;
        }
        let group = &germs[first..end];
        let closed = mark_carrier(skeleton, group, marks, cancel)?;
        if closed
            && let CanonicalCarrier::Circle(circle) = carrier(skeleton, owner).ok_or_else(invariant_error)?
        {
            mark_extrema(skeleton, group, marks, circle, predicates, cancel)?;
        }
        first = end;
    }
    Ok(())
}

/// 非空圆组中若所有端部均能沿圆在两侧延续，则片段并在圆周中既开又闭，
/// 由圆的连通性可知它恰为全圆。方向取自圆的几何参考序，独立于结果游走。
fn mark_carrier(
    skeleton: &ArrangementComponents<'_, '_, '_, '_>,
    group: &[u64],
    marks: &mut [u64],
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    let mut closed = true;
    let mut branches = group.iter().copied().peekable();
    while let Some(half) = branches.next() {
        observe(cancel)?;
        let first = Germ::read(skeleton, half)?;
        let mut paired = false;
        if let Some(&next) = branches.peek() {
            let second = Germ::read(skeleton, next)?;
            if second.vertex == first.vertex {
                if second.direction == first.direction {
                    return Err(invariant_error());
                }
                branches.next();
                paired = true;
                if let Some(&third) = branches.peek()
                    && Germ::read(skeleton, third)?.vertex == first.vertex
                {
                    return Err(invariant_error());
                }
            }
        }
        let mark = marks.get_mut(first.vertex).ok_or_else(invariant_error)?;
        *mark = if *mark == UNSET && paired { ORDINARY } else { REQUIRED };
        closed &= paired;
    }
    Ok(closed)
}

/// 已检圆子边开间横坐标严格单调。全圆的 L/R 不会落在子边内部，
/// 因此必能从已有精确顶点中找到，包含原事件已落在极值的情形。
fn mark_extrema(
    skeleton: &ArrangementComponents<'_, '_, '_, '_>,
    group: &[u64],
    marks: &mut [u64],
    circle: RationalCircleInput<'_, '_, '_>,
    predicates: &mut SupportPredicates<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut extrema = [None, None];
    for &half in group.iter().step_by(2) {
        observe(cancel)?;
        let vertex = Germ::read(skeleton, half)?.vertex;
        let point = skeleton.point(vertex).ok_or_else(invariant_error)?;
        let side = match predicates.refined_horizontal_extreme(&point, circle)? {
            Some(Less) => 0,
            Some(Greater) => 1,
            None => continue,
            Some(Equal) => return Err(invariant_error()),
        };
        if extrema[side].replace(vertex).is_some() {
            return Err(invariant_error());
        }
        if let [Some(left), Some(right)] = extrema {
            marks[left] = REQUIRED;
            marks[right] = REQUIRED;
            return Ok(());
        }
    }
    Err(invariant_error())
}
