use super::{
    CheckedArrangementRegion, RegionCheckStorage, RegionOwnership, region_check_capacity,
    verify_arrangement_boolean, verify_arrangement_intersection, verify_arrangement_region,
};
use crate::{
    CheckedEventEmbedding, EventEmbeddingStorage,
    arrangement_components_fixture::TOKEN,
    arrangement_material_fixture::{all_faces, with_material},
    event_embedding_capacity,
    event_merge_support::{Spec, arc, each_open, fragments, line, merge},
    verify_event_embedding,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, Result};
use cosmos_intersection::{
    ArcDirection::{Clockwise as CW, Counterclockwise as CCW},
    ArrangementMaterial, EventMerge, MaterialBooleanOperation::{Difference, Intersection, SymmetricDifference, Union},
    MaterialMember,
};

pub(super) fn embedded(
    candidate: &EventMerge<'_, '_, '_, '_, '_>,
    run: impl FnOnce(&CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>),
) {
    let plan = event_embedding_capacity(candidate, TOKEN).unwrap();
    let embedding = verify_event_embedding(
        candidate,
        candidate.original_contours(),
        EventEmbeddingStorage {
            indices: &mut vec![u64::MAX; plan.indices_layout().capacity()],
            workspace: &mut vec![u32::MAX; plan.workspace_layout().capacity()],
        },
        TOKEN,
    )
    .unwrap();
    run(&embedding);
}

fn check(
    candidate: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    owners: &[usize],
    short: bool,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let checked = certify(candidate, embedding, owners, short, cancel)?;
    assert!(core::ptr::eq(checked.material(), candidate));
    Ok(())
}

fn certify<'s, 'm, 'o, 'a, 'n, 'd, 'v>(
    candidate: &'v ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd>,
    embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    owners: &[usize],
    short: bool,
    cancel: CancellationToken<'_>,
) -> Result<CheckedArrangementRegion<'s, 'm, 'o, 'a, 'n, 'd, 'v>> {
    let plan = region_check_capacity(candidate, TOKEN)?;
    verify_arrangement_region(
        candidate,
        embedding,
        RegionOwnership {
            contour_owners: owners,
            input_count: candidate.input_count(),
            input: candidate.input().unwrap(),
        },
        RegionCheckStorage {
            indices: &mut vec![u64::MAX; plan.indices_layout().capacity()],
            workspace: &mut vec![u32::MAX; plan.workspace_layout().capacity() - usize::from(short)],
        },
        cancel,
    )
}

fn annulus() -> [Spec; 4] {
    [
        arc([0, 0, 4], [0, -2], [0, 2], CCW),
        arc([0, 0, 4], [0, 2], [0, -2], CCW),
        arc([0, 0, 1], [0, -1], [0, 1], CW),
        arc([0, 0, 1], [0, 1], [0, -1], CW),
    ]
}

#[test]
fn annular_material_and_empty_selection_certify_on_same_faces() {
    fragments(annulus(), |input| {
        let contours = each_open(&input);
        all_faces(&contours, |faces| {
            embedded(faces.components().rotation().events(), |fact| {
                let owners = [0; 4];
                for selected in [1, 0] {
                    with_material(faces, &owners, 2, selected, |candidate| {
                        check(candidate, fact, &owners, false, TOKEN).unwrap();
                        let inside = (0..faces.face_count())
                            .filter(|&face| candidate.member(face) == Some(MaterialMember::Inside))
                            .count();
                        assert_eq!(inside, usize::from(selected == 0));
                    });
                }
            });
        });
    });
}

#[test]
fn annular_material_uses_actual_probe_and_germ_widths_at_tight_budget() {
    fragments(annulus(), |input| {
        let contours = each_open(&input);
        all_faces(&contours, |faces| {
            let mut reader = vec![u32::MAX; faces.probe_workspace_layout().capacity()];
            let width = |v: &cosmos_numeric::RationalRef<'_, '_>| {
                v.numerator().magnitude().bit_len().max(v.denominator().bit_len())
            };
            // 圆心为零，两个半径平方为 4 和 1，全部顶点为有理整点。
            let (mut h, mut e, mut x) = (3, 3, 1);
            let mut hit_count = 0;
            for i in 0..faces.components().components().len() {
                let evidence = faces.probe(i, &mut reader, TOKEN).unwrap().unwrap();
                for value in evidence.x_bounds.iter().chain(&evidence.y_bounds).chain([&evidence.start[1]]) {
                    h = h.max(width(value));
                }
                e = e.max(h).max(width(&evidence.start[0]));
                if let Some(hit) = evidence.hit {
                    hit_count += 1;
                    let (center, root) = hit.x_parts();
                    x = x.max(width(center)).max(root.map_or(1, |(_, r)| width(r)));
                }
            }
            assert_eq!(hit_count, 1);
            let germ = 8 * 3 + 7;
            let (p, o, b) = cosmos_intersection::axis_probe_pair_layouts(h, e, true).unwrap();
            let c = cosmos_numeric::quadratic_comparison_capacity(germ.max(b).max(x))
                .unwrap().amplitude_layout().capacity();
            let a = cosmos_intersection::SupportPredicates::germ_workspace_words(germ).unwrap();
            let words = c + a + p + o + reader.len();
            embedded(faces.components().rotation().events(), |embedding| {
                let owners = [0; 4];
                with_material(faces, &owners, 1, 0, |candidate| {
                    let plan = region_check_capacity(candidate, TOKEN).unwrap();
                    assert_eq!(plan.workspace_layout().capacity(), words);
                    let index_bytes = plan.indices_layout().capacity() as u64 * 8;
                    let exact = index_bytes + 4 * words as u64;
                    let run = |ledger, cancel| {
                        super::check_budgeted_arrangement_region(
                            candidate, embedding, RegionOwnership {
                                contour_owners: &owners, input_count: 1, input: 0,
                            }, ledger, cancel,
                        ).map(|checked| assert!(core::ptr::eq(checked.material(), candidate)))
                    };
                    // 测试账目单独度量本入口增量的两项暂存费用。
                    let ledger = cosmos_runtime::ResourceLedger::new(0, 0, exact, exact).unwrap();
                    run(&ledger, TOKEN).unwrap();
                    let snapshot = ledger.snapshot();
                    assert_eq!((snapshot.high_water, snapshot.used, snapshot.pending), (exact, 0, 0));
                    let tight = cosmos_runtime::ResourceLedger::new(0, 0, exact - 1, exact - 1).unwrap();
                    assert_eq!(run(&tight, TOKEN).unwrap_err().code, ErrorCode::BudgetExceeded);
                    let snapshot = tight.snapshot();
                    assert_eq!((snapshot.high_water, snapshot.used, snapshot.pending), (index_bytes, 0, 0));
                    let state = CancellationState::new();
                    state.request_cancel();
                    let cancelled = cosmos_runtime::ResourceLedger::new(0, 0, exact, exact).unwrap();
                    assert_eq!(run(&cancelled, state.token()).unwrap_err().code, ErrorCode::Cancelled);
                    assert_eq!(cancelled.snapshot().high_water, 0);
                });
            });
        });
    });
}

#[test]
fn arc_and_diagonal_arrangement_has_exact_refined_germs() {
    let [a, b, c, d] = annulus();
    fragments([a, b, c, d, line([1, -1, 0], [-3, -3], [3, 3])], |input| {
        let contours = each_open(&input);
        all_faces(&contours, |faces| {
            embedded(faces.components().rotation().events(), |fact| {
                let owners = [0, 0, 0, 0, 1];
                with_material(faces, &owners, 2, 0, |candidate| {
                    check(candidate, fact, &owners, false, TOKEN).unwrap();
                    crate::arrangement_material_fixture::assert_diagonal(candidate);
                });
            });
        });
    });
}

#[test]
fn empty_arrangement_and_borrowed_storage_failures() {
    all_faces(&[], |faces| {
        embedded(faces.components().rotation().events(), |fact| {
            with_material(faces, &[], 1, 0, |candidate| {
                assert_eq!(
                    check(candidate, fact, &[], true, TOKEN).unwrap_err().code,
                    ErrorCode::RepresentationCapacityExceeded
                );
                let state = CancellationState::new();
                state.request_cancel();
                assert_eq!(
                    check(candidate, fact, &[], false, state.token())
                        .unwrap_err()
                        .code,
                    ErrorCode::Cancelled
                );
                check(candidate, fact, &[], false, TOKEN).unwrap();
            });
        });
    });
}

#[test]
fn other_event_batch_and_wrong_ownership_are_rejected() {
    fragments(annulus(), |input| {
        let contours = each_open(&input);
        all_faces(&contours, |faces| {
            let owners = [0; 4];
            with_material(faces, &owners, 2, 1, |candidate| {
                embedded(faces.components().rotation().events(), |fact| {
                    assert_eq!(
                        check(candidate, fact, &[0, 0, 0, 1], false, TOKEN)
                            .unwrap_err()
                            .code,
                        ErrorCode::ContractMismatch
                    );
                });
                merge(&contours, &[], |other| {
                    embedded(other, |fact| {
                        assert_eq!(
                            check(candidate, fact, &owners, false, TOKEN)
                                .unwrap_err()
                                .code,
                            ErrorCode::CandidateRejected
                        );
                    });
                });
            });
        });
    });
}

#[test]
fn boolean_binding_rejects_wrong_operation_and_sources_even_when_members_agree() {
    all_faces(&[], |faces| {
        let owners = [];
        embedded(faces.components().rotation().events(), |embedding| {
            with_material(faces, &owners, 2, 0, |a| {
                with_material(faces, &owners, 2, 1, |b| {
                    let checked_a = certify(a, embedding, &owners, false, TOKEN).unwrap();
                    let checked_b = certify(b, embedding, &owners, false, TOKEN).unwrap();
                    for operation in [Intersection, Union, Difference, SymmetricDifference] {
                        let mut members = [None];
                        let candidate = if operation == Intersection {
                            ArrangementMaterial::intersection(a, b, &mut members, TOKEN)
                        } else {
                            ArrangementMaterial::boolean(a, b, operation, &mut members, TOKEN)
                        }.unwrap();
                        assert_eq!(candidate.member(faces.unbounded_face()), Some(MaterialMember::Outside));
                        assert_eq!(candidate.input(), None);
                        assert_eq!(candidate.intersection_operands().is_some(), operation == Intersection);
                        let legacy = verify_arrangement_intersection(&candidate, &checked_a, &checked_b, TOKEN);
                        assert_eq!(legacy.err().map(|error| error.code),
                            (operation != Intersection).then_some(ErrorCode::CandidateRejected));
                        for expected in [Intersection, Union, Difference, SymmetricDifference] {
                            let result = verify_arrangement_boolean(&candidate, &checked_a, &checked_b, expected, TOKEN);
                            assert_eq!(result.err().map(|error| error.code),
                                (expected != operation).then_some(ErrorCode::CandidateRejected));
                        }
                        let reversed = verify_arrangement_boolean(&candidate, &checked_b, &checked_a, operation, TOKEN);
                        assert_eq!(reversed.err().unwrap().code, ErrorCode::CandidateRejected);
                    }
                    with_material(faces, &owners, 2, 1, |other_b| {
                        let mut members = [None];
                        let candidate = ArrangementMaterial::boolean(a, other_b, SymmetricDifference, &mut members, TOKEN).unwrap();
                        let foreign = verify_arrangement_boolean(&candidate, &checked_a, &checked_b, SymmetricDifference, TOKEN);
                        assert_eq!(foreign.err().unwrap().code, ErrorCode::CandidateRejected);
                    });
                });
            });
        });
    });
}
