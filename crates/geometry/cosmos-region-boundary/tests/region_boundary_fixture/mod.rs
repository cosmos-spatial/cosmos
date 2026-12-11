use crate::{
    arrangement_components_fixture::TOKEN,
    arrangement_material_fixture::{all_faces, with_material},
    event_merge_support::{Spec, each_open, fragments},
};
use cosmos_intersection::{ArrangementFaces, ContourInput};
use cosmos_region_boundary::{
    ArrangementRegionBoundary, RegionBoundaryStorage, RegionComponentKind::*,
    extract_region_boundary, region_boundary_capacity,
};
use cosmos_support_checker::{
    CheckedArrangementRegion, CheckedEventEmbedding, EventEmbeddingStorage, RegionCheckStorage,
    RegionOwnership, event_embedding_capacity, region_check_capacity, verify_arrangement_region,
    verify_event_embedding,
};

pub fn with_shapes<const N: usize>(
    shape: [Spec; N],
    owners: [usize; N],
    selected: usize,
    run: impl FnOnce(&CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>),
) {
    fragments(shape, |input| with_checked(&each_open(&input), &owners, selected, run));
}

pub fn with_checked(
    contours: &[ContourInput<'_, '_, '_>],
    owners: &[usize],
    selected: usize,
    run: impl FnOnce(&CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>),
) {
    with_face_embedding(contours, |faces, embedding| {
        with_checked_material(faces, embedding, owners, 2, selected, run);
    });
}

pub fn with_face_embedding(
    contours: &[ContourInput<'_, '_, '_>],
    run: impl FnOnce(
        &ArrangementFaces<'_, '_, '_, '_, '_>,
        &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    ),
) {
    all_faces(contours, |faces| {
        let events = faces.components().rotation().events();
        let cap = event_embedding_capacity(events, TOKEN).unwrap();
        let embedding = verify_event_embedding(
            events,
            contours,
            EventEmbeddingStorage {
                indices: &mut vec![u64::MAX; cap.indices_layout().capacity()],
                workspace: &mut vec![u32::MAX; cap.workspace_layout().capacity()],
            },
            TOKEN,
        )
        .unwrap();
        run(faces, &embedding);
    });
}

pub fn with_checked_material(
    faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    owners: &[usize],
    count: usize,
    selected: usize,
    run: impl FnOnce(&CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>),
) {
    with_material(faces, owners, count, selected, |material| {
        let cap = region_check_capacity(material, TOKEN).unwrap();
        let checked = verify_arrangement_region(
            material,
            embedding,
            RegionOwnership { contour_owners: owners, input_count: count, input: selected },
            RegionCheckStorage {
                indices: &mut vec![u64::MAX; cap.indices_layout().capacity()],
                workspace: &mut vec![u32::MAX; cap.workspace_layout().capacity()],
            },
            TOKEN,
        )
        .unwrap();
        run(&checked);
    });
}

pub fn extract(
    checked: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    run: impl FnOnce(&ArrangementRegionBoundary<'_, '_, '_, '_, '_, '_, '_, '_, '_>),
) {
    let cap = region_boundary_capacity(checked, TOKEN).unwrap();
    let mut output = vec![u64::MAX; cap.output_layout().capacity()];
    let result = {
        let mut workspace = vec![u64::MAX; cap.workspace_layout().capacity()];
        let result = extract_region_boundary(
            checked,
            RegionBoundaryStorage { output: &mut output, workspace: &mut workspace },
            TOKEN,
        )
        .unwrap();
        workspace.fill(u64::MAX);
        result
    };
    assert!(core::ptr::eq(result.checked(), checked));
    assert_eq!(result.boundary_edge_count(), cap.boundary_edge_count());
    run(&result);
    assert_walks(&result);
}

/// 参考检查从每条入边单独逆扫环序，用于小样例。
/// 同时从已检材料直接枚举应选方向，与游走输出作双向覆盖比对。
fn assert_walks(result: &ArrangementRegionBoundary<'_, '_, '_, '_, '_, '_, '_, '_, '_>) {
    use cosmos_intersection::MaterialMember::{Inside, Outside};

    let material = result.checked().material();
    let faces = material.faces();
    let skeleton = faces.components();
    let mut seen = vec![false; skeleton.half_edge_count()];
    let mut edge_count = 0;
    for walk_id in 0..result.walk_count() {
        let walk = result.walk(walk_id).unwrap();
        assert_eq!(walk.edges.start, edge_count);
        assert!(!walk.edges.is_empty());
        for edge_i in walk.edges.clone() {
            let edge = result.boundary_edge(edge_i).unwrap();
            assert!(!seen[edge.half_edge]);
            seen[edge.half_edge] = true;
            let half = skeleton.half_edge(edge.half_edge).unwrap();
            assert_eq!(half.endpoints, edge.endpoints);
            let [left, right] = faces.half_edge_faces(edge.half_edge).unwrap();
            assert_eq!(result.face_component(left), Some(edge.left_component));
            assert_eq!(result.face_component(right), Some(edge.right_component));
            assert_eq!(walk.left_component, edge.left_component);
            assert_eq!(result.component_kind(edge.left_component), Some(Interior));
            assert!(matches!(result.component_kind(edge.right_component), Some(Exterior | Hole)));
            let next_i = if edge_i + 1 == walk.edges.end { walk.edges.start } else { edge_i + 1 };
            let next = result.boundary_edge(next_i).unwrap();
            assert_eq!(next.endpoints[0], edge.endpoints[1]);

            let ring: Vec<_> = skeleton.outgoing(edge.endpoints[1]).unwrap().collect();
            let arrival = ring.iter().position(|&branch| branch == half.twin).unwrap();
            let expected_next = ring[..arrival]
                .iter()
                .rev()
                .chain(ring[arrival + 1..].iter().rev())
                .copied()
                .find(|&branch| material.half_edge_members(branch) != Some([Inside, Inside]))
                .unwrap();
            assert_eq!(material.half_edge_members(expected_next), Some([Inside, Outside]));
            assert_eq!(next.half_edge, expected_next);
        }
        edge_count = walk.edges.end;
    }
    assert_eq!(edge_count, result.boundary_edge_count());
    for (half, emitted) in seen.into_iter().enumerate() {
        assert_eq!(emitted, material.half_edge_members(half) == Some([Inside, Outside]));
    }
}
