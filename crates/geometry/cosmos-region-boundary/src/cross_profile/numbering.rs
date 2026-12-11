use super::{BoundaryEdge, Endpoint, Vertex};
use crate::storage::{capacity_error, invariant_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use core::cmp::Ordering;

#[derive(Clone, Copy, Default)]
pub struct NumberedEdge {
    pub endpoints: [usize; 2],
    pub walk: usize,
    pub next: usize,
    pub left: usize,
    pub right: usize,
}

#[derive(Clone, Copy, Default)]
pub struct WalkSlot {
    pub first: usize,
    pub count: usize,
    pub left: usize,
}

#[derive(Clone, Copy, Default)]
pub struct ComponentSlot {
    pub first: usize,
    pub count: usize,
}

pub struct NumberingWork<'a> {
    pub ends: &'a mut [Endpoint],
    pub points: &'a mut [usize],
    pub edges: &'a mut [NumberedEdge],
    pub walks: &'a mut [WalkSlot],
    pub components: &'a mut [ComponentSlot],
    pub mapping: &'a mut [usize],
    pub members: &'a mut [usize],
}

pub struct NumberedBoundary<'a> {
    pub geometry: &'a [BoundaryEdge],
    pub edges: &'a [NumberedEdge],
    pub walks: &'a [WalkSlot],
    pub components: &'a [ComponentSlot],
    pub members: &'a [usize],
    points: &'a [usize],
}

impl NumberedBoundary<'_> {
    pub fn point_count(&self) -> usize { self.points.len() }
    pub fn point(&self, index: usize) -> Vertex { self.geometry[self.points[index]].vertices[0] }
}

/// @brief 将单入单出的规范边组织为稳定点、边、游走和分量目录。
/// @pre 每个点有唯一首边及末边，成品几何键互异，各中间分量号稠密。
/// @post 稳定顺序与规范 01 一致，所有相邻及成员引用处于成品域。
/// @complexity E 条边与 P 个点，时间 O(E log E)，额外槽 O(E+P)，独占工作区，无分配。
pub fn number<'a>(
    geometry: &'a mut [BoundaryEdge], [interiors, holes]: [usize; 2],
    work: NumberingWork<'a>, cancel: CancellationToken<'_>,
) -> Result<NumberedBoundary<'a>> {
    number_by(geometry, [interiors, holes], work, cancel, |a, b| Ok(a.key().cmp(&b.key())))
}

pub(crate) fn number_by<'a>(
    geometry: &'a mut [BoundaryEdge], [interiors, holes]: [usize; 2],
    work: NumberingWork<'a>, cancel: CancellationToken<'_>,
    mut compare: impl FnMut(&BoundaryEdge, &BoundaryEdge) -> Result<Ordering>,
) -> Result<NumberedBoundary<'a>> {
    let NumberingWork { ends, points, edges, walks, components, mapping, members } = work;
    let component_count = interiors.checked_add(1).and_then(|n| n.checked_add(holes)).ok_or_else(capacity_error)?;
    if components.len() != component_count || mapping.len() != component_count || ends.len() != 2 * geometry.len()
        || points.len() != geometry.len() || edges.len() != geometry.len() || walks.len() != geometry.len() {
        return Err(invariant_error());
    }
    cosmos_intersection::try_sort(geometry, |a, b| { observe(cancel)?; compare(a, b) })?;
    for (code, row) in ends.iter_mut().enumerate() {
        observe(cancel)?;
        row.code = code;
    }
    let vertex = |code: usize| geometry[code / 2].vertices[code % 2];
    cosmos_intersection::try_sort(ends, |a, b| { observe(cancel)?; Ok(vertex(a.code).cmp(&vertex(b.code))) })?;
    for (p, pair) in ends.as_chunks::<2>().0.iter().enumerate() {
        observe(cancel)?;
        let [a, b] = pair.map(|e| e.code);
        if vertex(a) != vertex(b) || a % 2 == b % 2 { return Err(invariant_error()); }
        let (tail, head) = if a % 2 == 1 { (a / 2, b / 2) } else { (b / 2, a / 2) };
        points[p] = head;
        edges[tail].endpoints[1] = p;
        edges[head].endpoints[0] = p;
        edges[tail].next = head;
        edges[head].walk = usize::MAX;
    }
    let walk_count = label_walks(geometry, interiors, edges, walks, mapping, cancel)?;
    let walks = &walks[..walk_count];
    let mut next_hole = interiors + 1;
    for (edge, source) in edges.iter_mut().zip(geometry.iter()) {
        observe(cancel)?;
        edge.left = walks[edge.walk].left;
        edge.right = if source.right == 0 { 0 } else {
            let slot = &mut mapping[interiors + source.right];
            if *slot == 0 {
                *slot = next_hole;
                next_hole += 1;
            }
            *slot
        };
        components[edge.right].count += 1;
    }
    if next_hole != component_count { return Err(invariant_error()); }
    for walk in walks {
        observe(cancel)?;
        components[walk.left].count += 1;
    }
    let mut end = 0usize;
    for component in components.iter_mut() {
        observe(cancel)?;
        end = end.checked_add(component.count).ok_or_else(capacity_error)?;
        component.first = end - component.count;
    }
    let members = members.get_mut(..end).ok_or_else(invariant_error)?;
    for (target, component) in mapping.iter_mut().zip(components.iter()) {
        observe(cancel)?;
        *target = component.first;
    }
    for (id, walk) in walks.iter().enumerate() {
        observe(cancel)?;
        members[mapping[walk.left]] = id;
        mapping[walk.left] += 1;
    }
    for (id, edge) in edges.iter().enumerate() {
        observe(cancel)?;
        members[mapping[edge.right]] = id;
        mapping[edge.right] += 1;
    }
    Ok(NumberedBoundary { geometry, edges, walks, components, members, points })
}

fn label_walks(
    geometry: &[BoundaryEdge], interiors: usize, edges: &mut [NumberedEdge], walks: &mut [WalkSlot],
    mapping: &mut [usize], cancel: CancellationToken<'_>,
) -> Result<usize> {
    let (mut walk_id, mut next_interior) = (0, 1);
    for first in 0..edges.len() {
        observe(cancel)?;
        if edges[first].walk != usize::MAX { continue; }
        let slot = &mut mapping[geometry[first].left];
        if *slot == 0 {
            *slot = next_interior;
            next_interior += 1;
        }
        let (mut edge, mut count) = (first, 0);
        loop {
            observe(cancel)?;
            if edges[edge].walk != usize::MAX { return Err(invariant_error()); }
            edges[edge].walk = walk_id;
            count += 1;
            edge = edges[edge].next;
            if edge == first { break; }
        }
        walks[walk_id] = WalkSlot { first, count, left: *slot };
        walk_id += 1;
    }
    if next_interior != interiors + 1 { return Err(invariant_error()); }
    Ok(walk_id)
}
