use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::*;

use crate::canonical_support_fixture::with_complete;

pub const TOKEN: CancellationToken<'static> = CancellationToken::empty();

pub fn with_rotation(
    contours: &[ContourInput<'_, '_, '_>],
    check: impl FnOnce(&ArrangementRotation<'_, '_, '_, '_>),
) {
    with_complete(contours, |complete| {
        let c = complete.arrangement_rotation_capacity().unwrap();
        let mut offsets = vec![0; c.vertex_offset_slots()];
        let mut outgoing = vec![0; c.half_edge_slots()];
        let mut next = vec![0; c.half_edge_slots()];
        let mut workspace = vec![0; c.workspace_layout().capacity()];
        let rotation = complete.arrangement_rotation(ArrangementRotationStorage {
            vertex_offsets: &mut offsets, outgoing: &mut outgoing, left_next: &mut next,
            workspace: &mut workspace,
        }, TOKEN).unwrap();
        check(&rotation);
    });
}

pub fn with_components(
    rotation: &ArrangementRotation<'_, '_, '_, '_>,
    [short_amplitude, short_queue, short_workspace]: [usize; 3],
    cancel: CancellationToken<'_>,
    check: impl FnOnce(&ArrangementComponents<'_, '_, '_, '_>),
) -> Result<()> {
    let c = rotation.arrangement_components_capacity()?;
    let (h, v) = (c.half_edge_slots(), c.vertex_slots());
    let mut anchors: Vec<_> = (0..c.anchor_slots()).map(|_| ArrangementAnchorSlot::default()).collect();
    let mut amplitudes = vec![u32::MAX; c.anchor_amplitudes_layout().capacity() - short_amplitude];
    let mut edges = vec![ArrangementSubedgeSlot::default(); c.edge_slots()];
    let mut offsets = vec![usize::MAX; c.atom_offset_slots()];
    let mut left_next = vec![usize::MAX; h];
    let mut right_next = vec![usize::MAX; h];
    let mut left_cycles = vec![usize::MAX; h];
    let mut cycle_starts = vec![usize::MAX; h];
    let mut vertex_components = vec![usize::MAX; v];
    let mut components = vec![ArrangementComponent::default(); v];
    let mut queue = vec![usize::MAX; v - short_queue];
    let mut workspace = vec![u32::MAX; c.workspace_layout().capacity() - short_workspace];
    let result = rotation.arrangement_components(ArrangementComponentsStorage {
        anchors: &mut anchors, anchor_amplitudes: &mut amplitudes, edges: &mut edges,
        atom_offsets: &mut offsets, left_next: &mut left_next, right_next: &mut right_next,
        left_cycles: &mut left_cycles, cycle_starts: &mut cycle_starts,
        vertex_components: &mut vertex_components, components: &mut components,
        queue: &mut queue, workspace: &mut workspace,
    }, cancel);
    // 成功视图不借暂存。短槽和提前取消在初次写入前结束。
    match result {
        Ok(result) => {
            queue.fill(0);
            workspace.fill(0);
            assert_embedding(&result);
            check(&result);
            Ok(())
        }
        Err(error) => {
            assert!(offsets.iter().chain(&left_next).chain(&right_next).chain(&left_cycles)
                .chain(&cycle_starts).chain(&vertex_components).chain(&queue).all(|&v| v == usize::MAX));
            assert!(amplitudes.iter().chain(&workspace).all(|&v| v == u32::MAX));
            Err(error)
        }
    }
}

pub fn complete(
    contours: &[ContourInput<'_, '_, '_>],
    check: impl FnOnce(&ArrangementComponents<'_, '_, '_, '_>),
) {
    with_rotation(contours, |rotation| with_components(rotation, [0; 3], TOKEN, check).unwrap());
}

/// 以只读环序逐顶点核对左右转接及索引归属，并独立检查周期覆盖。
fn assert_embedding(result: &ArrangementComponents<'_, '_, '_, '_>) {
    let h = result.half_edge_count();
    let mut incidence = vec![false; h];
    for v in 0..result.vertex_count() {
        let ring = result.outgoing(v).unwrap().collect::<Vec<_>>();
        let component = result.component_of_vertex(v).unwrap();
        assert!(component < result.components().len());
        assert!(!ring.is_empty());
        for (i, &half) in ring.iter().enumerate() {
            assert!(!incidence[half]);
            incidence[half] = true;
            let edge = result.half_edge(half).unwrap();
            let twin = result.half_edge(edge.twin).unwrap();
            assert_eq!(edge.endpoints[0], v);
            assert_eq!(twin.endpoints, [edge.endpoints[1], v]);
            assert_eq!(twin.twin, half);
            assert_eq!(twin.atom, edge.atom);
            assert_eq!(twin.left_cycle, edge.right_cycle);
            assert_ne!(twin.direction, edge.direction);
            assert_eq!(result.component_of_vertex(edge.endpoints[1]), Some(component));
            assert_eq!(twin.left_next, ring[(i + ring.len() - 1) % ring.len()]);
            assert_eq!(twin.right_next, ring[(i + 1) % ring.len()]);
        }
    }
    assert!(incidence.iter().all(|&seen| seen));
    assert_geometry_cycles(result);
    assert!(result.point(result.vertex_count()).is_none());
    assert!(result.outgoing(result.vertex_count()).is_none());
    assert!(result.half_edge(h).is_none());
    assert!(result.sources(h).is_none());
    assert!(result.boundary_cycle(result.cycle_count()).is_none());
    assert!(result.subedges(result.rotation().events().edge_count()).is_none());
}

fn assert_geometry_cycles(result: &ArrangementComponents<'_, '_, '_, '_>) {
    let h = result.half_edge_count();
    let mut visited = vec![false; h];
    for cycle in 0..result.cycle_count() {
        let row = result.boundary_cycle(cycle).unwrap().take(h + 1).collect::<Vec<_>>();
        let first = row[0];
        assert_eq!(result.half_edge(*row.last().unwrap()).unwrap().left_next, first);
        for half in row {
            assert!(!visited[half]);
            assert_eq!(result.half_edge(half).unwrap().left_cycle, cycle);
            visited[half] = true;
        }
    }
    assert!(visited.iter().all(|&seen| seen));
}
