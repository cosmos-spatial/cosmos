use super::{
    arc::interior_extrema,
    storage::{ArrangementAnchorSlot, ArrangementSubedgeSlot},
};
use crate::{
    ArrangementRotation, FragmentIntersectionPoint, PrimitiveFragment,
    event_merge::compare::Comparison, horizontal_extrema,
    overlap_preflight::{invalid, observe},
};
use cosmos_foundation::Result;
use core::{mem, ops::Range};

/// 原顶点保持原编号，新增二价点排在其后；每个原子边对应一个非空连续子边范围。
pub(super) struct Subdivision<'s, 'a, 'n, 'd> {
    pub(super) rotation: &'s ArrangementRotation<'s, 'a, 'n, 'd>,
    pub(super) anchors: &'s [ArrangementAnchorSlot<'s>],
    pub(super) edges: &'s [ArrangementSubedgeSlot],
    atom_offsets: &'s [usize],
}

impl<'s, 'a, 'n, 'd> Subdivision<'s, 'a, 'n, 'd> {
    pub(super) fn vertex_count(&self) -> usize {
        self.rotation.events().point_count() + self.anchors.len()
    }

    pub(super) fn point(&self, vertex: usize) -> Option<FragmentIntersectionPoint<'_, 's, 'a, 'n, 'd>> {
        let events = self.rotation.events();
        if vertex < events.point_count() {
            return events.point(vertex);
        }
        Some(FragmentIntersectionPoint::Constructed(
            self.anchors.get(vertex - events.point_count())?.point.as_ref()?,
        ))
    }

    pub(super) fn subedges(&self, atom: usize) -> Option<Range<usize>> {
        let &start = self.atom_offsets.get(atom)?;
        Some(start..*self.atom_offsets.get(atom + 1)?)
    }

    /// 从原半边起点进入细分后链条的第一条半边。反向从链尾开始。
    pub(super) fn first_half(&self, half: usize) -> usize {
        let atom = half / 2;
        if half % 2 == 0 {
            2 * self.atom_offsets[atom]
        } else {
            2 * self.atom_offsets[atom + 1] - 1
        }
    }

    pub(super) fn outgoing(&self, vertex: usize) -> Option<impl Iterator<Item = usize> + '_> {
        let original = self.rotation.events().point_count();
        let (ring, added) = if vertex < original {
            (self.rotation.outgoing(vertex)?, None)
        } else {
            (&[][..], Some(self.anchors.get(vertex - original)?.outgoing))
        };
        Some(ring.iter().map(|&half| self.first_half(half)).chain(added.into_iter().flatten()))
    }

    pub(super) fn destination(&self, half: usize) -> usize {
        self.edges[half / 2].endpoints[1 - half % 2]
    }

    pub(super) fn west_predecessor(&self, vertex: usize, cmp: &mut Comparison<'_, '_>) -> Result<usize> {
        let original = self.rotation.events().point_count();
        if vertex < original {
            return Ok(self.first_half(self.rotation.west_predecessor(vertex, cmp)?));
        }
        // 内部新增的最左点只能是圆的左极值。其上方分支为逆时针环序首项。
        Ok(self.anchors[vertex - original].outgoing[0])
    }
}

/// @brief 将原子开边替换为同载体的非空链，保持两端邻接、方向及完整来源。
/// @pre 原嵌入来自完整事件批，槽已按该批 E/V/C 容量预检且互相独占。
/// 原子开边内部不交、不重合。同载体的某一水平极值至多为一条原子边内点，
/// 跨载体的实际交点已经在事件批登记，故新顶点均为二价且互不重复。
/// @complexity O(E + (A+C)L³)，A 为原子弧数，L 为数值分量位许可；无额外存储申请。
pub(super) fn build<'s, 'o, 'a, 'n, 'd>(
    rotation: &'s ArrangementRotation<'s, 'a, 'n, 'd>,
    anchors: &'s mut [ArrangementAnchorSlot<'o>],
    edges: &'s mut [ArrangementSubedgeSlot],
    atom_offsets: &'s mut [usize],
    mut amplitudes: &'o mut [u32],
    anchor_words: usize,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Subdivision<'s, 'a, 'n, 'd>>
where
    'o: 's,
{
    let events = rotation.events();
    let mut used_anchors = 0;
    let mut used_edges = 0;
    for (atom, offset) in atom_offsets[..events.edge_count()].iter_mut().enumerate() {
        observe(cmp.cancel)?;
        *offset = used_edges;
        let edge = events.edge(atom).ok_or_else(invalid)?;
        let [start, end] = edge.endpoints();
        let mut from = start;

        if let PrimitiveFragment::Arc { circle, .. } = events.source_fragment(edge.carrier_source()).ok_or_else(invalid)? {
            let cuts = interior_extrema([
                events.point(start).ok_or_else(invalid)?,
                events.point(end).ok_or_else(invalid)?,
            ], circle, cmp)?;
            if cuts.iter().any(Option::is_some) {
                let mut slots = [None, None];
                for positive in cuts.into_iter().flatten() {
                    let (slot, rest) = mem::take(&mut amplitudes).split_at_mut_checked(8 * anchor_words).ok_or_else(invalid)?;
                    amplitudes = rest;
                    slots[usize::from(positive)] = Some(slot);
                }
                let mut points = horizontal_extrema::construct(circle, slots, anchor_words, cmp)?;
                for positive in cuts.into_iter().flatten() {
                    let vertex = events.point_count() + used_anchors;
                    push_edge(edges, &mut used_edges, [from, vertex], atom)?;
                    let (forward, backward) = (2 * used_edges, 2 * used_edges - 1);
                    let outgoing = if positive { [forward, backward] } else { [backward, forward] };
                    *anchors.get_mut(used_anchors).ok_or_else(invalid)? = ArrangementAnchorSlot {
                        point: Some(points[usize::from(positive)].take().ok_or_else(invalid)?),
                        outgoing,
                    };
                    used_anchors += 1;
                    from = vertex;
                }
            }
        }
        push_edge(edges, &mut used_edges, [from, end], atom)?;
    }
    atom_offsets[events.edge_count()] = used_edges;
    Ok(Subdivision { rotation, anchors: &anchors[..used_anchors], edges: &edges[..used_edges], atom_offsets })
}

fn push_edge(
    edges: &mut [ArrangementSubedgeSlot],
    used: &mut usize,
    endpoints: [usize; 2],
    atom: usize,
) -> Result<()> {
    *edges.get_mut(*used).ok_or_else(invalid)? = ArrangementSubedgeSlot { endpoints, atom };
    *used += 1;
    Ok(())
}
