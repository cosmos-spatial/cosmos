use super::{assert_maps, assert_topology, check_keys};
use crate::{annulus, arrangement_components_fixture::TOKEN, region_boundary_fixture::with_checked};
use crate::canonical_partition::component_keys::with_keys;
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_region_boundary::{
    RegionBoundaryNumberingStorage, RegionComponentKind::{Exterior, Hole, Interior},
    build_region_boundary_numbering, region_boundary_numbering_capacity,
};

#[test]
fn empty_numbering_contains_only_the_exterior() {
    with_checked(&[], &[], 0, |checked| with_keys(checked, |keys| {
        let plan = region_boundary_numbering_capacity(keys, TOKEN).unwrap();
        assert_eq!(plan.output_layout().capacity(), 2);
        assert_eq!(plan.workspace_layout().capacity(), 0);
        let mut output = [u64::MAX; 2];
        let view = build_region_boundary_numbering(keys, RegionBoundaryNumberingStorage {
            output: &mut output, workspace: &mut [],
        }, TOKEN).unwrap();
        assert_eq!(view.point_count(), 0);
        assert_eq!(view.source_component(0), Some(0));
        assert_eq!(view.stable_component(0), Some(0));
        assert!(!assert_maps(&view));
        assert_topology(&view, &[], &[], &[(Exterior, &[])]);
    }));
}

#[test]
fn numbering_short_buffers_cancel_and_reborrow() {
    check_keys(annulus(), [0; 4], |keys| {
        let plan = region_boundary_numbering_capacity(keys, TOKEN).unwrap();
        let (slots, words) = (plan.output_layout().capacity(), plan.workspace_layout().capacity());
        assert_eq!(slots, 30);
        assert!(words > 0);
        let mut output = vec![u64::MAX; slots + 1];
        let mut workspace = vec![u32::MAX; words + 1];
        let state = CancellationState::new();
        state.request_cancel();
        assert_eq!(region_boundary_numbering_capacity(keys, state.token()).err().unwrap().code, ErrorCode::Cancelled);
        for (out, work, cancel, expected) in [
            (slots - 1, words, TOKEN, ErrorCode::RepresentationCapacityExceeded),
            (slots, words - 1, TOKEN, ErrorCode::RepresentationCapacityExceeded),
            (0, 0, state.token(), ErrorCode::Cancelled),
        ] {
            let error = build_region_boundary_numbering(keys, RegionBoundaryNumberingStorage {
                output: &mut output[..out], workspace: &mut workspace[..work],
            }, cancel).err().expect("写前失败不能交付编号视图");
            assert_eq!(error.code, expected);
            assert!(output.iter().all(|&slot| slot == u64::MAX));
            assert!(workspace.iter().all(|&word| word == u32::MAX));
        }
        for _ in 0..2 {
            let view = build_region_boundary_numbering(keys, RegionBoundaryNumberingStorage {
                output: &mut output, workspace: &mut workspace,
            }, TOKEN).unwrap();
            assert_eq!(workspace[words], u32::MAX);
            workspace[..words].fill(u32::MAX);
            assert_maps(&view);
            assert_topology(&view, &[[1, 2], [2, 1], [0, 3], [3, 0]],
                &[(1, &[0, 1]), (1, &[2, 3])],
                &[(Exterior, &[2, 3]), (Interior, &[0, 1]), (Hole, &[0, 1])]);
            assert_eq!(output[slots], u64::MAX);
            output[..slots].fill(u64::MAX);
        }
    });
}
