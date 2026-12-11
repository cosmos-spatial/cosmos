use super::oracle::with_partition;
use crate::{
    annulus,
    arrangement_components_fixture::TOKEN,
    region_boundary_fixture::{extract, with_checked, with_shapes},
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_region_boundary::{
    RegionBoundaryPartitionStorage, partition_region_boundary, region_boundary_partition_capacity,
};

#[test]
fn empty_partition_has_no_slots_and_keeps_exterior_source() {
    let check = |checked: &cosmos_support_checker::CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>| {
        extract(checked, |boundary| {
            let layout = region_boundary_partition_capacity(boundary, TOKEN).unwrap();
            assert_eq!([
                layout.output_layout().allocation_bytes(),
                layout.indices_layout().allocation_bytes(),
                layout.workspace_layout().allocation_bytes(),
            ], [0; 3]);
            with_partition(boundary, |result| {
                assert_eq!((result.point_count(), result.edge_count(), result.walk_count()), (0, 0, 0));
                assert_eq!(boundary.exterior_component(), 0);
            });
        });
    };
    with_checked(&[], &[], 0, check);
    with_shapes(annulus(), [0; 4], 1, check);
}

#[test]
fn all_short_buffers_and_cancel_fail_before_writing() {
    with_shapes(annulus(), [0; 4], 0, |checked| extract(checked, |boundary| {
        let layout = region_boundary_partition_capacity(boundary, TOKEN).unwrap();
        let output_slots = layout.output_layout().capacity();
        let index_slots = layout.indices_layout().capacity();
        let words = layout.workspace_layout().capacity();
        let mut output = vec![u64::MAX; output_slots + 1];
        let mut indices = vec![u64::MAX; index_slots + 1];
        let mut workspace = vec![u32::MAX; words + 1];
        let state = CancellationState::new();
        state.request_cancel();
        assert_eq!(
            region_boundary_partition_capacity(boundary, state.token()).err().unwrap().code,
            ErrorCode::Cancelled,
        );
        for (end_o, end_i, end_w, cancel, expected) in [
            (output_slots - 1, index_slots, words, TOKEN, ErrorCode::RepresentationCapacityExceeded),
            (output_slots, index_slots - 1, words, TOKEN, ErrorCode::RepresentationCapacityExceeded),
            (output_slots, index_slots, words - 1, TOKEN, ErrorCode::RepresentationCapacityExceeded),
            (output_slots, index_slots, words, state.token(), ErrorCode::Cancelled),
        ] {
            let error = partition_region_boundary(
                boundary,
                RegionBoundaryPartitionStorage {
                    output: &mut output[..end_o], indices: &mut indices[..end_i], workspace: &mut workspace[..end_w],
                },
                cancel,
            ).err().expect("失败调用不能封存结果");
            assert_eq!(error.code, expected);
            assert!(output.iter().chain(&indices).all(|&value| value == u64::MAX));
            assert!(workspace.iter().all(|&value| value == u32::MAX));
        }
        for _ in 0..2 {
            let result = partition_region_boundary(
                boundary,
                RegionBoundaryPartitionStorage { output: &mut output, indices: &mut indices, workspace: &mut workspace },
                TOKEN,
            ).unwrap();
            indices[..index_slots].fill(0);
            workspace[..words].fill(0);
            assert_eq!((result.edge_count(), result.piece_count()), (4, 8));
            assert!(result.edge(0).is_some());
            assert_eq!(output[output_slots], u64::MAX);
            assert_eq!(indices[index_slots], u64::MAX);
            assert_eq!(workspace[words], u32::MAX);
        }
    }));
}
