use super::{
    capacity::{CanonicalSupportCapacity, overflow},
    storage::{CanonicalPointSlot, SupportPieceSlot},
};
use crate::{
    EventMerge, FragmentIntersectionPoint, PrimitiveFragment, RationalCircleInput,
    event_merge::{compare::Comparison, sort::try_sort},
    horizontal_extrema,
    overlap_preflight::{invalid, observe},
};
use cosmos_foundation::Result;
use core::cmp::Ordering;

pub(super) fn point<'s, 'a, 'n, 'd>(
    events: &'s EventMerge<'_, 's, 'a, 'n, 'd>,
    points: &'s [CanonicalPointSlot<'s>],
    index: usize,
) -> Option<FragmentIntersectionPoint<'s, 's, 'a, 'n, 'd>> {
    if index < events.point_count() {
        return events.point(index);
    }
    Some(FragmentIntersectionPoint::Constructed(points.get(index)?.anchor.as_ref()?))
}

/// 几何局部价数只计原子开边的半支，第三支和不同载体都使该点必留。
/// 在同一载体原子开边内部不重合，所以同载体的两支只能一进一出。
pub(super) fn mark_junctions(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    points: &mut [CanonicalPointSlot<'_>],
    cmp: &Comparison<'_, '_>,
) -> Result<()> {
    for index in 0..events.edge_count() {
        observe(cmp.cancel)?;
        let edge = events.edge(index).ok_or_else(invalid)?;
        let carrier = edge.carrier_source();
        for endpoint in edge.endpoints() {
            let slot = &mut points[endpoint];
            if slot.degree == 0 {
                slot.first_carrier = carrier;
            }
            slot.keep |= slot.first_carrier != carrier;
            slot.degree = (slot.degree + 1).min(3);
        }
    }
    Ok(())
}

/// @brief 建立按载体连续存储的子区间，且每组首位从必要点或真缺口之后开始。
/// @pre events 是完整的原子支撑，points 已记原事件价数；所有槽按实际 V/E/C 预检。
/// @post 仅完整圆加入左右锚点。同值原端点优先，内部锚点严格切开原子弧。
/// 每个子区间只引用一个原子边，沿其参考方向继承覆盖。错误只影响未发布槽。
/// O(E log(E+1) L³) 时间与 O(E+C) 控制槽，E 为原子边数，C 为不同圆载体数。
/// L 为分量位许可。临时工作区独占，幅值与活输入分离。
pub(super) fn build<'anchor>(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    points: &mut [CanonicalPointSlot<'anchor>],
    atom_order: &mut [usize],
    pieces: &mut [SupportPieceSlot],
    mut amplitudes: &'anchor mut [u32],
    capacity: &CanonicalSupportCapacity,
    cmp: &mut Comparison<'_, '_>,
) -> Result<(usize, usize)> {
    sort_atoms(events, atom_order, cmp)?;
    let mut start = 0;
    let mut used_points = events.point_count();
    let mut used_pieces = 0;
    while start < atom_order.len() {
        observe(cmp.cancel)?;
        let carrier = events.edge(atom_order[start]).ok_or_else(invalid)?.carrier_source();
        let mut end = start + 1;
        while end < atom_order.len() {
            observe(cmp.cancel)?;
            if events.edge(atom_order[end]).ok_or_else(invalid)?.carrier_source() != carrier {
                break;
            }
            end += 1;
        }

        let atoms = &atom_order[start..end];
        let circle = match events.source_fragment(carrier).ok_or_else(invalid)? {
            PrimitiveFragment::Arc { circle, .. } if full_circle(events, atoms, cmp)? => Some(circle),
            _ => None,
        };
        let anchors = match circle {
            Some(circle) => {
                let words = capacity.anchor_words.checked_mul(8).ok_or_else(overflow)?;
                let (left, rest) = amplitudes.split_at_mut_checked(words).ok_or_else(invalid)?;
                let (right, rest) = rest.split_at_mut_checked(words).ok_or_else(invalid)?;
                amplitudes = rest;
                let [l, r] = horizontal_extrema::construct(
                    circle, [Some(left), Some(right)], capacity.anchor_words, cmp,
                )?;
                let indices = [used_points, used_points + 1];
                points[indices[0]].anchor = l;
                points[indices[1]].anchor = r;
                used_points += 2;
                // 周序从 R 开始，先登记 R 再登记 L。
                Some((circle, [indices[1], indices[0]]))
            }
            None => None,
        };

        let group_start = used_pieces;
        for &atom in atoms {
            observe(cmp.cancel)?;
            let [start, end] = events.edge(atom).ok_or_else(invalid)?.endpoints();
            let mut from = start;
            if let Some((circle, indices)) = anchors {
                for mid in interiors(events, points, [start, end], circle, indices, cmp)?.into_iter().flatten() {
                    push(pieces, &mut used_pieces, [from, mid], atom)?;
                    from = mid;
                }
            }
            push(pieces, &mut used_pieces, [from, end], atom)?;
        }
        rotate_to_boundary(&mut pieces[group_start..used_pieces], points, cmp)?;
        start = end;
    }
    Ok((used_points, used_pieces))
}

fn sort_atoms(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    atoms: &mut [usize],
    cmp: &mut Comparison<'_, '_>,
) -> Result<()> {
    for (i, slot) in atoms.iter_mut().enumerate() {
        observe(cmp.cancel)?;
        *slot = i;
    }
    try_sort(atoms, |&l, &r| {
        observe(cmp.cancel)?;
        let l = events.edge(l).ok_or_else(invalid)?;
        let r = events.edge(r).ok_or_else(invalid)?;
        let carrier = l.carrier_source();
        let carrier_order = carrier.cmp(&r.carrier_source());
        if carrier_order != Ordering::Equal {
            return Ok(carrier_order);
        }
        let (l, r) = (l.endpoints()[0], r.endpoints()[0]);
        match events.source_fragment(carrier).ok_or_else(invalid)? {
            PrimitiveFragment::Segment { .. } => Ok(l.cmp(&r)),
            PrimitiveFragment::Arc { circle, .. } => cmp.points(
                events.point(l).ok_or_else(invalid)?,
                events.point(r).ok_or_else(invalid)?,
                Some(circle),
            ),
        }
    })
}

/// 共同载体的原子弧已覆盖周序中一组不重合开间。尾首也相接才无周向缺口。
fn full_circle(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    atoms: &[usize],
    cmp: &Comparison<'_, '_>,
) -> Result<bool> {
    let mut from = events.edge(*atoms.last().ok_or_else(invalid)?).ok_or_else(invalid)?.endpoints()[1];
    for &atom in atoms {
        observe(cmp.cancel)?;
        let [start, end] = events.edge(atom).ok_or_else(invalid)?.endpoints();
        if from != start {
            return Ok(false);
        }
        from = end;
    }
    Ok(true)
}

fn interiors(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    points: &mut [CanonicalPointSlot<'_>],
    [start, end]: [usize; 2],
    circle: RationalCircleInput<'_, '_, '_>,
    anchors: [usize; 2],
    cmp: &mut Comparison<'_, '_>,
) -> Result<[Option<usize>; 2]> {
    let compare = |l, r, cmp: &mut Comparison<'_, '_>| {
        cmp.points(point(events, points, l).ok_or_else(invalid)?, point(events, points, r).ok_or_else(invalid)?, Some(circle))
    };
    let wraps = compare(start, end, cmp)? == Ordering::Greater;
    let [sr, sl] = [compare(start, anchors[0], cmp)?, compare(start, anchors[1], cmp)?];
    let [re, le] = [compare(anchors[0], end, cmp)?, compare(anchors[1], end, cmp)?];
    let mut insert = [None, None];
    for (i, (s, e)) in [(sr, re), (sl, le)].into_iter().enumerate() {
        if s == Ordering::Equal {
            points[start].keep = true;
        } else if e == Ordering::Equal {
            points[end].keep = true;
        } else {
            let before = s == Ordering::Less;
            let after = e == Ordering::Less;
            if (wraps && (before || after)) || (!wraps && before && after) {
                points[anchors[i]].keep = true;
                insert[i] = Some(anchors[i]);
            }
        }
    }
    // 若从起点先遇 L、越过周序切口后才遇 R，双锚点的输出次序与线性周序相反。
    if sr == Ordering::Greater && sl == Ordering::Less {
        insert.swap(0, 1);
    }
    Ok(insert)
}

fn push(pieces: &mut [SupportPieceSlot], used: &mut usize, endpoints: [usize; 2], atom: usize) -> Result<()> {
    *pieces.get_mut(*used).ok_or_else(invalid)? = SupportPieceSlot { endpoints, atom };
    *used += 1;
    Ok(())
}

fn rotate_to_boundary(
    pieces: &mut [SupportPieceSlot],
    points: &[CanonicalPointSlot<'_>],
    cmp: &Comparison<'_, '_>,
) -> Result<()> {
    let mut prior = pieces.last().ok_or_else(invalid)?.endpoints[1];
    for (i, piece) in pieces.iter().enumerate() {
        observe(cmp.cancel)?;
        let [start, end] = piece.endpoints;
        if prior != start || points[start].required() {
            if i != 0 {
                // 三次反转在线性时间内完成旋转，可在大组内检查取消。
                let (prefix, suffix) = pieces.split_at_mut(i);
                reverse(prefix, cmp)?;
                reverse(suffix, cmp)?;
                reverse(pieces, cmp)?;
            }
            return Ok(());
        }
        prior = end;
    }
    Err(invalid())
}

fn reverse(pieces: &mut [SupportPieceSlot], cmp: &Comparison<'_, '_>) -> Result<()> {
    for i in 0..pieces.len() / 2 {
        observe(cmp.cancel)?;
        pieces.swap(i, pieces.len() - 1 - i);
    }
    Ok(())
}
