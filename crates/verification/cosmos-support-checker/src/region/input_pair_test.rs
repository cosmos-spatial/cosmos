use super::{RegionCheckStorage, RegionOwnership, region_check_capacity,
    verify_arrangement_input_pair, verify_arrangement_region};
use crate::{
    CheckedEventEmbedding, EventEmbeddingStorage, arrangement_components_fixture::TOKEN,
    arrangement_faces_fixture::with_faces, arrangement_material_fixture::{all_faces, with_material},
    event_embedding_capacity, event_merge_support::{arc, each_open, fragments},
    verify_event_embedding,
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{
    ArcDirection::Counterclockwise, ArrangementFaces, ArrangementMaterial,
};

fn two_disks(
    run: impl FnOnce(&ArrangementFaces<'_, '_, '_, '_, '_>,
        &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>),
) {
    fragments([
        arc([0, 0, 4], [0, -2], [0, 2], Counterclockwise),
        arc([0, 0, 4], [0, 2], [0, -2], Counterclockwise),
        arc([5, 0, 4], [5, -2], [5, 2], Counterclockwise),
        arc([5, 0, 4], [5, 2], [5, -2], Counterclockwise),
    ], |raw| {
        let contours = each_open(&raw);
        all_faces(&contours, |faces| {
            let events = faces.components().rotation().events();
            let plan = event_embedding_capacity(events, TOKEN).unwrap();
            let checked = verify_event_embedding(events, &contours, EventEmbeddingStorage {
                indices: &mut vec![u64::MAX; plan.indices_layout().capacity()],
                workspace: &mut vec![u32::MAX; plan.workspace_layout().capacity()],
            }, TOKEN).unwrap();
            run(faces, &checked);
        });
    });
}

const OWNERS: [usize; 4] = [0, 0, 1, 1];

fn with_work(
    a: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    run: impl FnOnce(RegionCheckStorage<'_>),
) {
    let plan = region_check_capacity(a, TOKEN).unwrap();
    run(RegionCheckStorage {
        indices: &mut vec![u64::MAX; plan.indices_layout().capacity()],
        workspace: &mut vec![u32::MAX; plan.workspace_layout().capacity()],
    });
}

#[test]
fn paired_check_rejects_wrong_b_input_owners_and_face_identity() {
    two_disks(|faces, embedding| {
        with_material(faces, &OWNERS, 2, 0, |a| {
            with_work(a, |work| {
                let error = verify_arrangement_input_pair([a, a], embedding, &OWNERS, work, TOKEN)
                    .err().unwrap();
                assert_eq!(error.code, ErrorCode::ContractMismatch);
            });
            with_material(faces, &[0; 4], 2, 1, |wrong_owners| {
                with_work(a, |work| {
                    let error = verify_arrangement_input_pair(
                        [a, wrong_owners], embedding, &OWNERS, work, TOKEN,
                    ).err().unwrap();
                    assert_eq!(error.code, ErrorCode::ContractMismatch);
                });
            });
            with_faces(faces.components(), 16, false, TOKEN, |other_faces| {
                with_material(other_faces, &OWNERS, 2, 1, |other_b| {
                    with_work(a, |work| {
                        assert!(core::ptr::eq(
                            a.faces().components().rotation().events(),
                            other_b.faces().components().rotation().events(),
                        ));
                        let error = verify_arrangement_input_pair(
                            [a, other_b], embedding, &OWNERS, work, TOKEN,
                        ).err().unwrap();
                        assert_eq!(error.code, ErrorCode::CandidateRejected);
                    });
                });
            }).unwrap();
        });
    });
}

#[test]
fn paired_check_and_original_agree_on_b_material() {
    two_disks(|faces, embedding| {
        with_material(faces, &OWNERS, 2, 0, |a| {
            with_material(faces, &OWNERS, 2, 1, |b| {
                with_work(b, |work| {
                    let original = verify_arrangement_region(b, embedding, RegionOwnership {
                        contour_owners: &OWNERS, input_count: 2, input: 1,
                    }, work, TOKEN);
                    assert!(core::ptr::eq(original.unwrap().material(), b));
                });
                with_work(a, |work| {
                    let [checked_a, checked_b] = verify_arrangement_input_pair([a, b], embedding, &OWNERS, work, TOKEN).unwrap();
                    assert!(core::ptr::eq(checked_a.material(), a));
                    assert!(core::ptr::eq(checked_b.material(), b));
                });
                with_work(a, |work| {
                    let state = CancellationState::new();
                    state.request_cancel();
                    let error = verify_arrangement_input_pair(
                        [a, b], embedding, &OWNERS, work, state.token(),
                    ).err().unwrap();
                    assert_eq!(error.code, ErrorCode::Cancelled);
                });
            });
        });
    });
}
