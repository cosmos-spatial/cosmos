use crate::{arrangement_components_fixture::TOKEN, arrangement_material_fixture::{all_faces, with_material}};
use cosmos_intersection::{ArcDirection, ArrangementMaterial};
use cosmos_region_boundary::*;
use cosmos_region_boundary_checker::{
    CheckedRegionBoundaryNumbering, RegionBoundaryCheckStorage, region_boundary_check_capacity,
    verify_region_boundary_numbering,
};
use cosmos_support_checker::{
    CheckedArrangementRegion, CheckedEventEmbedding, EventEmbeddingStorage, RegionCheckStorage, RegionOwnership,
    event_embedding_capacity, region_check_capacity, verify_arrangement_region, verify_event_embedding,
};
use crate::event_merge_support::{Spec, arc, each_open, fragments};

type Checked<'s> = CheckedArrangementRegion<'s, 's, 's, 's, 's, 's, 's>;
type Numbering<'s> = RegionBoundaryNumbering<'s, 's>;

pub fn circle(x: i32, radius: i32, direction: ArcDirection) -> [Spec; 2] {
    let carrier = [x, 0, radius * radius];
    let a = [x, -radius];
    let b = [x, radius];
    [arc(carrier, a, b, direction), arc(carrier, b, a, direction)]
}

/// 经过正常生产入口，把实际不可变候选直接交给测试。这里不执行生产库的测试 oracle。
pub fn with_numbering(checked: &Checked<'_>, test: impl FnOnce(&Numbering<'_>)) {
    let cap = region_boundary_capacity(checked, TOKEN).unwrap();
    let mut output = vec![0; cap.output_layout().capacity()];
    let boundary = extract_region_boundary(checked, RegionBoundaryStorage {
        output: &mut output, workspace: &mut vec![0; cap.workspace_layout().capacity()],
    }, TOKEN).unwrap();

    let cap = region_boundary_partition_capacity(&boundary, TOKEN).unwrap();
    let mut output = vec![0; cap.output_layout().capacity()];
    let partition = partition_region_boundary(&boundary, RegionBoundaryPartitionStorage {
        output: &mut output, indices: &mut vec![0; cap.indices_layout().capacity()],
        workspace: &mut vec![0; cap.workspace_layout().capacity()],
    }, TOKEN).unwrap();

    let cap = region_boundary_walk_starts_capacity(&partition, TOKEN).unwrap();
    let mut output = vec![0; cap.output_layout().capacity()];
    let starts = select_region_boundary_walk_starts(&partition, RegionBoundaryWalkStartsStorage {
        output: &mut output, workspace: &mut vec![0; cap.workspace_layout().capacity()],
    }, TOKEN).unwrap();

    let cap = region_boundary_component_keys_capacity(&starts, TOKEN).unwrap();
    let mut output = vec![0; cap.output_layout().capacity()];
    let keys = build_region_boundary_component_keys(&starts, RegionBoundaryComponentKeysStorage {
        output: &mut output, workspace: &mut vec![0; cap.workspace_layout().capacity()],
    }, TOKEN).unwrap();

    let cap = region_boundary_numbering_capacity(&keys, TOKEN).unwrap();
    let mut output = vec![0; cap.output_layout().capacity()];
    let candidate = build_region_boundary_numbering(&keys, RegionBoundaryNumberingStorage {
        output: &mut output, workspace: &mut vec![0; cap.workspace_layout().capacity()],
    }, TOKEN).unwrap();
    test(&candidate);
}

pub fn certify<'a, 's>(checked: &Checked<'s>, candidate: &'a Numbering<'s>) -> &'a Numbering<'s> {
    certify_numbering(checked, candidate).candidate()
}

pub fn certify_numbering<'a, 's>(
    checked: &Checked<'s>, candidate: &'a Numbering<'s>,
) -> CheckedRegionBoundaryNumbering<'a, 's, 's> {
    let cap = region_boundary_check_capacity(checked, candidate, TOKEN).unwrap();
    let result = verify_region_boundary_numbering(checked, candidate, RegionBoundaryCheckStorage {
        indices: &mut vec![0; cap.indices_layout().capacity()],
        workspace: &mut vec![0; cap.workspace_layout().capacity()],
    }, TOKEN).unwrap();
    assert!(core::ptr::eq(result.candidate(), candidate));
    result
}

pub fn with_material_certificates(test: impl FnOnce(&Checked<'_>, &Checked<'_>, &Checked<'_>)) {
    fragments(circle(0, 2, ArcDirection::Counterclockwise), |fragments| {
        let contours = each_open(&fragments);
        all_faces(&contours, |faces| {
            let events = faces.components().rotation().events();
            let cap = event_embedding_capacity(events, TOKEN).unwrap();
            let embedding = verify_event_embedding(events, &contours, EventEmbeddingStorage {
                indices: &mut vec![0; cap.indices_layout().capacity()],
                workspace: &mut vec![0; cap.workspace_layout().capacity()],
            }, TOKEN).unwrap();
            let owners = [0, 0];
            with_material(faces, &owners, 2, 0, |material| {
                with_material(faces, &owners, 2, 1, |other_input| {
                    test(
                        &certify_material(material, &embedding, &owners),
                        &certify_material(material, &embedding, &owners),
                        &certify_material(other_input, &embedding, &owners),
                    );
                });
            });
        });
    });
}

fn certify_material<'s>(
    material: &'s ArrangementMaterial<'s, 's, 's, 's, 's, 's>,
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    owners: &[usize],
) -> Checked<'s> {
    let cap = region_check_capacity(material, TOKEN).unwrap();
    verify_arrangement_region(material, embedding, RegionOwnership {
        contour_owners: owners, input_count: 2, input: material.input().unwrap(),
    }, RegionCheckStorage {
        indices: &mut vec![0; cap.indices_layout().capacity()],
        workspace: &mut vec![0; cap.workspace_layout().capacity()],
    }, TOKEN).unwrap()
}
