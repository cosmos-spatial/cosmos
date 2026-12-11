use crate::{
    error::{observe, rejected, require},
    points::PRESENT,
    source::{Source, UNSET, carrier, index, slot},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, CanonicalCarrier, MaterialMember::{Inside, Outside}, SourceDirection, SupportPredicates};
use cosmos_region_boundary::RegionBoundaryGeometry;
use core::cmp::Ordering::{Equal, Greater};

/// @brief 查看实际候选块，每个选中半边恰一次，并检验几何及稳定引用。
/// @pre `next` 和 `parent` 来自已检全体真面。`marks` 已核对完整必留点集。
/// @post 严格几何序、正确块内外后继，与真实有向子区间无缝拼接。
/// @complexity B 条选中子边占 B 次精确载体比较量级，E 条规范边占 O(E) 次键比较。
/// 运行 O((B+E)L³)，额外控制空间 O(1)，暂存由调用方预留。
pub(super) fn verify_blocks(
    source: &Source<'_, '_, '_>,
    marks: &[u64],
    next: &[u64],
    seen: &mut [u64],
    parent: &[u64],
    root_labels: &[u64],
    predicates: &mut SupportPredicates<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    for entry in seen.iter_mut() {
        observe(cancel)?;
        *entry = UNSET;
    }
    let candidate = source.candidate;
    let faces = source.material.faces();
    let skeleton = faces.components();
    let mut cursor = 0;
    for source_edge in 0..candidate.edge_count() {
        observe(cancel)?;
        let part = source.partition.edge(source_edge).ok_or_else(rejected)?;
        require(part.pieces.start == cursor && !part.pieces.is_empty()
            && part.pieces.end <= source.partition.piece_count())?;
        cursor = part.pieces.end;
        let stable = candidate.stable_edge(source_edge).ok_or_else(rejected)?;
        let edge = candidate.edge(stable).ok_or_else(rejected)?;
        let walk = candidate.source_walk(edge.walk).ok_or_else(rejected)?;
        let raw_walk = source.boundary.walk(walk).ok_or_else(rejected)?;
        let first_half = source.piece(part.pieces.start)?.1.half_edge;
        let first = skeleton.half_edge(first_half).ok_or_else(rejected)?;
        let support = carrier(skeleton, &first)?;
        verify_geometry(part.geometry, support, first.direction, predicates)?;
        verify_geometry(edge.geometry, support, first.direction, predicates)?;
        let [start, end] = part.endpoints;
        let [from, to] = [source.partition.source_vertex(start), source.partition.source_vertex(end)];
        require(from == Some(first.endpoints[0]) && from != to)?;
        require([Some(edge.endpoints[0]), Some(edge.endpoints[1])]
            == [candidate.stable_point(start), candidate.stable_point(end)])?;

        let mut expected_half = first_half;
        let mut end_vertex = first.endpoints[0];
        for piece in part.pieces.clone() {
            observe(cancel)?;
            let (raw_index, raw) = source.piece(piece)?;
            let half = raw.half_edge;
            require(half == expected_half && raw_walk.edges.contains(&raw_index))?;
            let occurrence = seen.get_mut(half / 2).ok_or_else(rejected)?;
            require(*occurrence == UNSET)?;
            require(source.material.half_edge_members(half) == Some([Inside, Outside]))?;
            *occurrence = slot(stable)?;
            let physical = skeleton.half_edge(half).ok_or_else(rejected)?;
            require(physical.endpoints == raw.endpoints && physical.endpoints[0] == end_vertex)?;
            let at_start = piece == part.pieces.start;
            require((marks[end_vertex] == PRESENT) == at_start)?;
            require(physical.direction == first.direction
                && predicates.carriers(support, carrier(skeleton, &physical)?)? == Equal)?;
            let [left, right] = faces.half_edge_faces(half).ok_or_else(rejected)?;
            require(root_labels[index(parent[left])?] == slot(edge.left_component)?
                && root_labels[index(parent[right])?] == slot(edge.right_component)?)?;
            require([raw.left_component, raw.right_component] == [part.left_component, part.right_component]
                && candidate.stable_component(raw.left_component) == Some(edge.left_component)
                && candidate.stable_component(raw.right_component) == Some(edge.right_component))?;
            end_vertex = physical.endpoints[1];
            expected_half = index(next[half / 2])?;
        }
        require(to == Some(end_vertex) && marks[end_vertex] == PRESENT)?;
        let next_source = candidate.source_edge(edge.successor).ok_or_else(rejected)?;
        let next_block = source.partition.edge(next_source).ok_or_else(rejected)?;
        require(expected_half == source.piece(next_block.pieces.start)?.1.half_edge)?;
    }
    require(cursor == source.partition.piece_count())?;
    for (&emitted, &successor) in seen.iter().zip(next) {
        observe(cancel)?;
        require((emitted == UNSET) == (successor == UNSET))?;
    }
    Ok(())
}

fn verify_geometry(
    actual: RegionBoundaryGeometry<'_, '_, '_>,
    support: CanonicalCarrier<'_, '_, '_>,
    direction: SourceDirection,
    predicates: &mut SupportPredicates<'_, '_>,
) -> Result<()> {
    let actual = match actual {
        RegionBoundaryGeometry::Segment(line) => CanonicalCarrier::Line(line),
        RegionBoundaryGeometry::Arc { circle, direction: arc } => {
            require(matches!((arc, direction),
                (ArcDirection::Counterclockwise, SourceDirection::Forward)
                | (ArcDirection::Clockwise, SourceDirection::Reverse)))?;
            CanonicalCarrier::Circle(circle)
        }
    };
    require(predicates.carriers(actual, support)? == Equal)
}

/// 在块的精确几何和端点绑定均核对后，比对相邻完整边键。全序的传递性给出全批有序且互异。
pub(super) fn verify_edge_order(
    source: &Source<'_, '_, '_>,
    workspace: &mut [u32],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut previous = None;
    for stable in 0..source.candidate.edge_count() {
        observe(cancel)?;
        let key = source.candidate.edge_key(stable).ok_or_else(rejected)?;
        if let Some(previous) = previous {
            require(key.compare(&previous, workspace, cancel)? == Greater)?;
        }
        previous = Some(key);
    }
    Ok(())
}
