use super::{certify_windings, check_budgeted_arrangement_fill};
use crate::{
    arrangement_components_fixture::TOKEN,
    arrangement_material_fixture::all_faces,
    event_merge_support::{each_open, fragments, line, merge},
    region::{RegionOwnership, check_budgeted_arrangement_region, tests::embedded, verify_budgeted_geometry},
};
use cosmos_foundation::ErrorCode;
use cosmos_intersection::{ArrangementWindingStorage, ContourClosure::Closed, ContourInput, FillRule::{EvenOdd, NonZero}};
use cosmos_runtime::ResourceLedger;

#[test]
fn winding_certificate_rejects_other_rules_sources_and_forged_values() {
    fragments([
        line([0, 1, 0], [0, 0], [4, 0]),
        line([1, 0, -4], [4, 0], [4, 4]),
        line([0, 1, -4], [4, 4], [0, 4]),
        line([1, 0, 0], [0, 4], [0, 0]),
    ], |source| {
        let contours = [0, 1].map(|_| ContourInput { fragments: &source, closure: Closed });
        all_faces(&contours, |faces| {
            let cap = faces.material_capacity().unwrap();
            let mut windings = vec![None; cap.face_slots()];
            let mut members = vec![None; cap.face_slots()];
            let candidate = faces.material_for_fill(EvenOdd, ArrangementWindingStorage {
                windings: &mut windings, members: &mut members,
                atom_deltas: &mut vec![0; cap.atom_slots()], queue: &mut vec![0; cap.face_slots()],
            }, TOKEN).unwrap();
            assert_eq!(candidate.input(), None);
            assert_eq!(candidate.atom_delta(0), None);
            assert_eq!(candidate.half_edge_delta(0), None);
            assert!(candidate.boolean_operands().is_none());
            let exterior = faces.unbounded_face();
            let (rule, good) = candidate.fill_witness().unwrap();
            assert_eq!(rule, EvenOdd);
            assert_eq!(good.len(), 2);
            assert_eq!(good[exterior], Some(0));
            assert_eq!(good[exterior ^ 1], Some(2));
            let ledger = ResourceLedger::new(0, 0, u64::MAX, u64::MAX).unwrap();
            embedded(faces.components().rotation().events(), |fact| {
                let checked = check_budgeted_arrangement_fill(&candidate, fact, EvenOdd, &ledger, TOKEN).unwrap();
                assert!(core::ptr::eq(checked.material(), &candidate));
                let error = check_budgeted_arrangement_fill(&candidate, fact, NonZero, &ledger, TOKEN).err().unwrap();
                assert_eq!(error.code, ErrorCode::CandidateRejected);
                let strict = check_budgeted_arrangement_region(&candidate, fact, RegionOwnership {
                    contour_owners: &[0, 0], input_count: 1, input: 0,
                }, &ledger, TOKEN);
                assert_eq!(strict.err().unwrap().code, ErrorCode::ContractMismatch);
            });
            merge(&contours, &[], |other| {
                embedded(other, |fact| {
                    let error = check_budgeted_arrangement_fill(&candidate, fact, EvenOdd, &ledger, TOKEN).err().unwrap();
                    assert_eq!(error.code, ErrorCode::CandidateRejected);
                });
            });

            verify_budgeted_geometry(&candidate, &ledger, TOKEN).unwrap();
            // 所有绕数同时加 2，保持每条边的差值与奇偶选面，仅无界锚点失效。
            let mut shifted = [Some(2); 2];
            shifted[exterior ^ 1] = Some(4);
            assert_eq!(certify_windings(&candidate, &shifted, EvenOdd, TOKEN).err().unwrap().code,
                ErrorCode::CandidateRejected);
            // 原绕数满足锚点与边差。按非零规则复核时，候选遗漏了内面。
            assert_eq!(certify_windings(&candidate, good, NonZero, TOKEN).err().unwrap().code,
                ErrorCode::CandidateRejected);
            // 0 和 4 仍为偶数，仅逐边方程能拒绝这两个内面值。
            for wrong in [Some(0), Some(4), None] {
                let mut mutated = good.to_vec();
                mutated[exterior ^ 1] = wrong;
                assert_eq!(certify_windings(&candidate, &mutated, EvenOdd, TOKEN).err().unwrap().code,
                    ErrorCode::CandidateRejected);
            }
            assert_eq!((ledger.snapshot().used, ledger.snapshot().pending), (0, 0));
            ledger.seal().unwrap();
        });

        let open = each_open(&source);
        all_faces(&open, |faces| {
            let cap = faces.material_capacity().unwrap();
            let error = faces.material_for_fill(NonZero, ArrangementWindingStorage {
                windings: &mut vec![None; cap.face_slots()], members: &mut vec![None; cap.face_slots()],
                atom_deltas: &mut vec![0; cap.atom_slots()], queue: &mut vec![0; cap.face_slots()],
            }, TOKEN).err().unwrap();
            assert_eq!(error.code, ErrorCode::ContractMismatch);
        });
    });
}
