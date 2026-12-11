use super::{
    ContourPassageKind, ContourRelationConclusion, ContourRelationConclusionKind,
    ContourRelationKind, ContourRelationStorage, OriginalFragmentPosition,
    classify::PointClassifier, contour_relation_capacity, incidence::Incidences,
    passage_key::PassageKey, recognize_contour_relation, visits::two_at,
};
use crate::{
    CheckedEventEmbedding, EventEmbeddingStorage, event_embedding_capacity,
    event_merge_support::{Limits, arc, each_open, fragments, line, run as run_merge},
    fragment_candidates_support::{with_measured_candidates, with_merge},
    verify_event_embedding,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::{
    ArcDirection::{Clockwise, Counterclockwise},
    ContourClosure, ContourInput,
};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn with_checked<T>(
    contours: &[ContourInput<'_, '_, '_>],
    run: impl FnOnce(&CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>) -> T,
) -> T {
    let mut run = Some(run);
    let mut output = None;
    with_measured_candidates(contours, TOKEN, |candidates| {
        with_merge(candidates, |events| {
            let cap = event_embedding_capacity(events, TOKEN).unwrap();
            let checked = verify_event_embedding(
                events,
                contours,
                EventEmbeddingStorage {
                    indices: &mut vec![u64::MAX; cap.indices_layout().capacity()],
                    workspace: &mut vec![u32::MAX; cap.workspace_layout().capacity()],
                },
                TOKEN,
            )
            .unwrap();
            output = Some(run.take().unwrap()(&checked));
        });
    })
    .unwrap();
    output.unwrap()
}

fn recognize(contours: &[ContourInput<'_, '_, '_>]) -> ContourRelationConclusion {
    with_checked(contours, |checked| {
        let cap = contour_relation_capacity(checked, TOKEN).unwrap();
        recognize_contour_relation(
            checked,
            ContourRelationStorage {
                indices: &mut vec![u64::MAX; cap.indices_layout().capacity()],
                workspace: &mut vec![u32::MAX; cap.workspace_layout().capacity()],
            },
            TOKEN,
        )
        .unwrap()
    })
}

fn position(source: OriginalFragmentPosition) -> (u64, u64) {
    (source.contour(), source.fragment())
}

#[test]
fn raw_crossing_preserves_original_occurrences_after_subdivision() {
    let recognize = |input: &[ContourInput<'_, '_, '_>]| {
        crate::recognize_raw_contour_relation(input, TOKEN).unwrap()
    };
    fragments(
        [line([0, 1, 0], [-4, 0], [4, 0]), line([1, 0, 0], [0, -3], [0, 3])],
        |sources| {
            let value = recognize(&each_open(&sources));
            assert_eq!(value.kind(), ContourRelationConclusionKind::HasRelation);
            let report = value.report().unwrap();
            assert_eq!(report.kind(), ContourRelationKind::Crossing);
            let mut positions = report.passages().unwrap().map(|p| {
                assert_eq!(p.kind(), ContourPassageKind::Interior);
                position(p.fragment().unwrap())
            });
            positions.sort_unstable();
            assert_eq!(positions, [(0, 0), (1, 0)]);
        },
    );
    let value = fragments(
        [
            line([0, 1, 0], [-4, 0], [0, 0]),
            line([0, 1, 0], [0, 0], [4, 0]),
            line([1, 0, 0], [0, -3], [0, 3]),
        ],
        |sources| recognize(&[
            ContourInput { fragments: &sources[..2], closure: ContourClosure::Open },
            ContourInput { fragments: &sources[2..], closure: ContourClosure::Open },
        ]),
    );
    let report = value.report().unwrap();
    assert_eq!(report.kind(), ContourRelationKind::Crossing);
    let passages = report.passages().unwrap();
    assert_eq!(passages.iter().find_map(|p| p.join()).unwrap().map(position), [(0, 0), (0, 1)]);
    assert_eq!(position(passages.iter().find_map(|p| p.fragment()).unwrap()), (1, 0));
}

#[test]
fn crossing_survives_input_subdivision() {
    fragments(
        [line([0, 1, 0], [-4, 0], [4, 0]), line([1, 0, 0], [0, -3], [0, 3])],
        |sources| {
            let value = recognize(&each_open(&sources));
            let report = value.report().unwrap();
            assert_eq!(value.kind(), ContourRelationConclusionKind::HasRelation);
            assert_eq!(report.kind(), ContourRelationKind::Crossing);
            assert!(report.overlap().is_none());
            let mut positions = report.passages().unwrap().map(|p| {
                assert_eq!(p.kind(), ContourPassageKind::Interior);
                assert!(p.join().is_none());
                position(p.fragment().unwrap())
            });
            positions.sort_unstable();
            assert_eq!(positions, [(0, 0), (1, 0)]);
        },
    );
    let report = fragments(
        [
            line([0, 1, 0], [-4, 0], [0, 0]),
            line([0, 1, 0], [0, 0], [4, 0]),
            line([1, 0, 0], [0, -3], [0, 3]),
        ],
        |sources| recognize(&[
            ContourInput { fragments: &sources[..2], closure: ContourClosure::Open },
            ContourInput { fragments: &sources[2..], closure: ContourClosure::Open },
        ]).report().unwrap(),
    );
    // 几何输入、工作区和成功值均已结束，报告仍能按值读回次序。
    assert_eq!(report.kind(), ContourRelationKind::Crossing);
    let passages = report.passages().unwrap();
    let join = passages.iter().find(|p| p.kind() == ContourPassageKind::Join).unwrap();
    let interior = passages.iter().find(|p| p.kind() == ContourPassageKind::Interior).unwrap();
    assert_eq!(join.join().unwrap().map(position), [(0, 0), (0, 1)]);
    assert!(join.fragment().is_none());
    assert_eq!(position(interior.fragment().unwrap()), (1, 0));
}

#[test]
fn exact_line_arc_contact_and_irrational_arc_arc_crossing() {
    fragments(
        [
            line([0, 1, 0], [-2, 0], [2, 0]),
            arc([0, 1, 1], [-1, 1], [1, 1], Counterclockwise),
        ],
        |sources| {
            let report = recognize(&each_open(&sources)).report().unwrap();
            assert_eq!(report.kind(), ContourRelationKind::Contact);
            assert!(report.passages().unwrap().iter().all(|p| p.kind() == ContourPassageKind::Interior));
        },
    );
    fragments(
        [
            line([0, 1, 0], [-2, 0], [2, 0]),
            arc([0, -1, 1], [-1, -1], [0, 0], Clockwise),
            arc([0, 1, 1], [0, 0], [1, 1], Counterclockwise),
        ],
        |sources| {
            let input = [
                ContourInput { fragments: &sources[..1], closure: ContourClosure::Open },
                ContourInput { fragments: &sources[1..], closure: ContourClosure::Open },
            ];
            // 两次线圆求交都相切，但完整经过的两条弧进入直线的不同侧。
            let report = recognize(&input).report().unwrap();
            assert_eq!(report.kind(), ContourRelationKind::Crossing);
            assert_eq!(report.passages().unwrap().iter().find_map(|p| p.join()).unwrap().map(position),
                [(1, 0), (1, 1)]);
        },
    );
    fragments(
        [
            arc([0, 0, 4], [2, 0], [-2, 0], Counterclockwise),
            arc([2, 0, 4], [4, 0], [0, 0], Counterclockwise),
        ],
        |sources| {
            let report = recognize(&each_open(&sources)).report().unwrap();
            assert_eq!(report.kind(), ContourRelationKind::Crossing);
            assert!(report.passages().unwrap().iter().all(|p| p.kind() == ContourPassageKind::Interior));
        },
    );
}

#[test]
fn ring_closure_is_explicit_and_preserves_ordered_join_sources() {
    fragments(
        [
            line([0, 1, 0], [0, 0], [4, 0]),
            line([1, 1, -4], [4, 0], [0, 4]),
            line([1, 0, 0], [0, 4], [0, 0]),
            line([1, -1, 0], [-2, -2], [0, 0]),
        ],
        |sources| {
            let closed = ContourInput { fragments: &sources[..3], closure: ContourClosure::Closed };
            let open = ContourInput { closure: ContourClosure::Open, ..closed };
            let external = ContourInput { fragments: &sources[3..], closure: ContourClosure::Open };
            let none = recognize(core::slice::from_ref(&closed));
            assert_eq!(none.kind(), ContourRelationConclusionKind::NoRelation);
            assert!(none.report().is_none());
            let report = recognize(&[open]).report().unwrap();
            assert_eq!(report.kind(), ContourRelationKind::Contact);
            let passages = report.passages().unwrap();
            let start = passages.iter().find(|p| p.kind() == ContourPassageKind::OpenStart).unwrap();
            let end = passages.iter().find(|p| p.kind() == ContourPassageKind::OpenEnd).unwrap();
            assert_eq!(position(start.fragment().unwrap()), (0, 0));
            assert_eq!(position(end.fragment().unwrap()), (0, 2));

            let report = recognize(&[closed, external]).report().unwrap();
            assert_eq!(report.kind(), ContourRelationKind::Contact);
            let passages = report.passages().unwrap();
            let join = passages.iter().find_map(|p| p.join()).unwrap();
            assert_eq!(join.map(position), [(0, 2), (0, 0)]);
        },
    );
}

#[test]
fn two_passages_from_one_contour_are_not_a_join() {
    fragments(
        [
            line([1, -1, 0], [-2, -2], [2, 2]),
            line([0, 1, -2], [2, 2], [-2, 2]),
            line([1, 1, 0], [-2, 2], [2, -2]),
            line([0, 1, 2], [2, -2], [-2, -2]),
        ],
        |sources| {
            let input = [ContourInput { fragments: &sources, closure: ContourClosure::Closed }];
            let report = recognize(&input).report().unwrap();
            assert_eq!(report.kind(), ContourRelationKind::Crossing);
            let mut positions = report.passages().unwrap().map(|p| position(p.fragment().unwrap()));
            positions.sort_unstable();
            assert_eq!(positions, [(0, 0), (0, 2)]);
        },
    );
}

#[test]
fn coincident_arcs_keep_distinct_original_appearances() {
    fragments(
        [arc([0, 0, 4], [2, 0], [-2, 0], Counterclockwise)],
        |sources| {
            let input = each_open(&sources);
            let report = recognize(&[ContourInput { ..input[0] }, ContourInput { ..input[0] }])
                .report().unwrap();
            assert_eq!(report.kind(), ContourRelationKind::Overlap);
            assert!(report.passages().is_none());
            let mut positions = report.overlap().unwrap().map(position);
            positions.sort_unstable();
            assert_eq!(positions, [(0, 0), (1, 0)]);
        },
    );
}

#[test]
fn foldback_overlap_does_not_hide_other_pairs_at_the_same_vertex() {
    fragments(
        [
            line([0, 1, 0], [-2, 0], [0, 0]),
            line([0, 1, 0], [0, 0], [-2, 0]),
            line([0, 1, 0], [-3, 0], [3, 0]),
            line([1, 0, 0], [0, -3], [0, 3]),
        ],
        |sources| {
            let fold = ContourInput { fragments: &sources[..2], closure: ContourClosure::Open };
            let input = [
                ContourInput { ..fold },
                ContourInput { fragments: &sources[2..3], closure: ContourClosure::Open },
                ContourInput { fragments: &sources[3..], closure: ContourClosure::Open },
            ];
            let report = recognize(&[fold]).report().unwrap();
            assert_eq!(report.kind(), ContourRelationKind::Overlap);
            let mut positions = report.overlap().unwrap().map(position);
            positions.sort_unstable();
            assert_eq!(positions, [(0, 0), (0, 1)]);

            with_checked(&input, |checked| {
                let cap = contour_relation_capacity(checked, TOKEN).unwrap();
                let mut indices = vec![u64::MAX; cap.indices_layout().capacity()];
                let mut workspace = vec![u32::MAX; cap.workspace_layout().capacity()];
                let mut classifier = PointClassifier::new(&cap, &mut workspace, TOKEN).unwrap();
                let events = checked.events();
                let incidence = Incidences::new(events, &mut indices, TOKEN).unwrap();
                let vertex = events.source(0).unwrap().endpoints()[1];
                let join = PassageKey::Join(0, 1);
                let horizontal = PassageKey::Interior(2);
                let vertical = PassageKey::Interior(3);
                assert!(two_at(events, &incidence, vertex, super::kind::RelationScope::EntireBatch, |key| key == join, TOKEN).unwrap().is_none());
                for (keys, expected) in [
                    ([join, horizontal], ContourRelationKind::Overlap),
                    ([join, vertical], ContourRelationKind::Contact),
                    ([horizontal, vertical], ContourRelationKind::Crossing),
                ] {
                    let pair = two_at(events, &incidence, vertex, super::kind::RelationScope::EntireBatch, |key| keys.contains(&key), TOKEN)
                        .unwrap().unwrap();
                    assert_eq!(classifier.at(events, vertex, pair).unwrap().kind(), expected);
                }
            });
        },
    );
}

#[test]
fn empty_batch_and_failed_calls_do_not_forge_conclusions() {
    assert_eq!(recognize(&[]).kind(), ContourRelationConclusionKind::NoRelation);
    fragments(
        [
            line([0, 1, 0], [-4, 0], [4, 0]),
            line([1, 0, 0], [0, -2], [0, 2]),
            line([0, 1, -4], [8, 4], [9, 4]),
            line([0, 1, -4], [10, 4], [11, 4]),
        ],
        |sources| {
            let input = [
                ContourInput { fragments: &sources[..1], closure: ContourClosure::Open },
                ContourInput { fragments: &sources[1..2], closure: ContourClosure::Open },
                ContourInput { fragments: &sources[2..], closure: ContourClosure::Open },
            ];
            assert_eq!(run_merge(&input, &[[0, 1]], Limits::default(), TOKEN, |_| {
                panic!("非法后续轮廓不能产出事件批");
            }).unwrap_err().code, ErrorCode::ContractMismatch);
            let empty_contour = ContourInput { fragments: &[], closure: ContourClosure::Open };
            let late_empty = [ContourInput { ..input[0] }, ContourInput { ..input[1] }, empty_contour];
            assert_eq!(run_merge(&late_empty, &[[0, 1]], Limits::default(), TOKEN, |_| {
                panic!("非法空轮廓不能产出事件批");
            }).unwrap_err().code, ErrorCode::ContractMismatch);
            let falsely_closed = ContourInput { closure: ContourClosure::Closed, ..input[0] };
            let bad_closure = [falsely_closed];
            assert_eq!(run_merge(&bad_closure, &[], Limits::default(), TOKEN, |_| {
                panic!("断开的闭合声明不能产出事件批");
            }).unwrap_err().code, ErrorCode::ContractMismatch);
            for invalid in [&input[..], &late_empty[..], &bad_closure[..]] {
                assert_eq!(with_measured_candidates(invalid, TOKEN, |_| {
                    panic!("非法输入不能进入完整归并");
                }).unwrap_err().code, ErrorCode::ContractMismatch);
            }

            with_checked(&input[..2], |checked| {
                let cap = contour_relation_capacity(checked, TOKEN).unwrap();
                let mut indices = vec![u64::MAX; cap.indices_layout().capacity()];
                let mut workspace = vec![u32::MAX; cap.workspace_layout().capacity()];
                let short = workspace.len() - 1;
                let error = recognize_contour_relation(checked, ContourRelationStorage {
                    indices: &mut indices, workspace: &mut workspace[..short],
                }, TOKEN).unwrap_err();
                assert_eq!(error.code, ErrorCode::RepresentationCapacityExceeded);
                let state = CancellationState::new();
                state.request_cancel();
                let error = recognize_contour_relation(checked, ContourRelationStorage {
                    indices: &mut indices, workspace: &mut workspace,
                }, state.token()).unwrap_err();
                assert_eq!(error.code, ErrorCode::Cancelled);
                let result = recognize_contour_relation(checked, ContourRelationStorage {
                    indices: &mut indices, workspace: &mut workspace,
                }, TOKEN).unwrap();
                assert_eq!(result.report().unwrap().kind(), ContourRelationKind::Crossing);
            });
        },
    );
}
