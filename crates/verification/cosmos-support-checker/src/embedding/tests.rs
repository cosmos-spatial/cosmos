use super::{EventEmbeddingStorage, event_embedding_capacity, verify_event_embedding};
use crate::event_merge_support::{
    arc, arc_points, assert_vertex, each_open, fragments, line, line_points, merge, overlap::segment::q, r,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, Result};
use cosmos_intersection::{ArcDirection, EventMerge};

fn check(
    candidate: &EventMerge<'_, '_, '_, '_, '_>,
    short_indices: bool,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let cap = event_embedding_capacity(candidate, CancellationToken::empty())?;
    let mut indices = vec![u64::MAX; cap.indices_layout().capacity() - usize::from(short_indices)];
    let mut workspace = vec![u32::MAX; cap.workspace_layout().capacity()];
    let verified = verify_event_embedding(
        candidate,
        candidate.original_contours(),
        EventEmbeddingStorage {
            indices: &mut indices,
            workspace: &mut workspace,
        },
        cancel,
    )?;
    assert!(core::ptr::eq(verified.events(), candidate));
    Ok(())
}

#[test]
fn equivalent_but_foreign_original_is_rejected() {
    fragments([line([0, 1, 0], [-2, 0], [2, 0])], |sources| {
        let originals = each_open(&sources);
        let equivalent = each_open(&sources);
        let reject = |candidate: &EventMerge<'_, '_, '_, '_, '_>| {
            let state = CancellationState::new();
            let verify = |cancel| verify_event_embedding(
                candidate, &equivalent,
                EventEmbeddingStorage { indices: &mut [], workspace: &mut [] },
                cancel,
            ).err().unwrap().code;
            // 绑定失败在短区前，入口已取消时两项业务检查都不会开始。
            assert_eq!(verify(state.token()), ErrorCode::CandidateRejected);
            state.request_cancel();
            assert_eq!(verify(state.token()), ErrorCode::Cancelled);
        };
        merge(&originals, &[], reject);
        use crate::fragment_candidates_support::{with_measured_candidates, with_merge};
        with_measured_candidates(&originals, CancellationToken::empty(), |batch| {
            with_merge(batch, |candidate| {
                assert!(candidate.qualified_contours().is_some());
                reject(candidate);
            });
        }).unwrap();
    });
}

#[test]
fn omitted_crossing_and_t_contact_are_rejected() {
    for start in [[0, -2], [0, 0]] {
        fragments(
            [
                line([0, 1, 0], [-2, 0], [2, 0]),
                line([1, 0, 0], start, [0, 2]),
            ],
            |sources| {
                let input = each_open(&sources);
                merge(&input, &[], |candidate| {
                    assert_eq!(
                        check(candidate, false, CancellationToken::empty())
                            .unwrap_err()
                            .code,
                        ErrorCode::CandidateRejected
                    );
                });
                merge(&input, &[[0, 1]], |candidate| {
                    check(candidate, false, CancellationToken::empty()).unwrap();
                });
            },
        );
    }
}

#[test]
fn closed_box_tangency_at_interior_arc_extremum_is_required() {
    fragments(
        [
            arc([0, 0, 4], [0, 2], [0, -2], ArcDirection::Clockwise),
            line([1, 0, -2], [2, 0], [2, 3]),
            line([1, 0, -4], [4, 0], [4, 3]),
        ],
        |sources| {
            let input = each_open(&sources);
            merge(&input, &[], |candidate| {
                assert_eq!(
                    check(candidate, false, CancellationToken::empty())
                        .unwrap_err()
                        .code,
                    ErrorCode::CandidateRejected
                );
            });
            merge(&input, &[[0, 1]], |candidate| {
                check(candidate, false, CancellationToken::empty()).unwrap();
            });
        },
    );
}

#[test]
fn line_only_crossing_preserves_wide_quadratic_endpoints() {
    use cosmos_intersection::FragmentIntersectionPoint::Constructed;
    use cosmos_numeric::quadratic_comparison_capacity;

    let cancel = CancellationToken::empty();
    // 两条单位系数直线的交点输出界为 15 位。原端点根内数占 31 位，实际顶点按一个 limb 取 32 位。
    let radicand = (1_073_741_825, 1_073_741_824);
    let endpoint = |positive| [q((0, 1), positive, radicand), r(0, 1)];
    fragments([
        line_points([(0, 1), (1, 1), (0, 1)], endpoint(false), endpoint(true)),
        line([1, 0, 0], [0, -1], [0, 1]),
    ], |sources| {
        let input = each_open(&sources);
        let limit = 16 * 1024 * 1024;
        let ledger = cosmos_runtime::ResourceLedger::new(0, 0, limit, limit).unwrap();
        crate::with_complete_contour_events(&input, input.len(), [1, 31], &ledger, cancel, |complete| {
            let events = complete.events();
            assert_eq!((events.point_count(), events.edge_count()), (5, 4));
            assert!(matches!(events.point(2), Some(Constructed(_))));
            assert_vertex(events, 2, [r(0, 1), r(0, 1)]);
            let checked = crate::check_complete_event_embedding(complete, &input, &ledger, cancel)?;
            assert!(core::ptr::eq(checked.events(), events));

            let cap = event_embedding_capacity(events, cancel)?;
            let words = |bits| quadratic_comparison_capacity(bits).unwrap().amplitude_layout().capacity();
            assert_eq!(cap.pair_widths.original_bits(), [1, 31]);
            assert_eq!((cap.pair_work, cap.pair_output, cap.compare.input_max_bits()), (words(31), 4, 32));
            assert_eq!(cap.workspace_layout().capacity(), words(31) + 4 + words(32));

            let mut indices = vec![0; cap.indices_layout().capacity()];
            let mut workspace = vec![0; cap.workspace_layout().capacity() - 1];
            let mut verify = |cancel| verify_event_embedding(
                events, &input, EventEmbeddingStorage { indices: &mut indices, workspace: &mut workspace }, cancel,
            ).err().unwrap().code;
            assert_eq!(verify(cancel), ErrorCode::RepresentationCapacityExceeded);
            let state = CancellationState::new();
            state.request_cancel();
            assert_eq!(verify(state.token()), ErrorCode::Cancelled);
            Ok(())
        }).unwrap();
        assert_eq!(ledger.snapshot().used, 0);
    });
}

#[test]
fn rational_circle_axis_layout_and_crossing_are_checked() {
    use cosmos_intersection::{ArcDirection::Clockwise, FragmentIntersectionPoint::Constructed};
    let cancel = CancellationToken::empty();
    fragments([
        arc([0, 0, 1], [-1, 0], [1, 0], Clockwise),
        arc_points([(1, 256), (0, 1), (1, 1)],
            [r(-255, 256), r(0, 1)], [r(257, 256), r(0, 1)], Clockwise),
    ], |sources| {
        let input = each_open(&sources);
        merge(&input, &[[0, 1]], |candidate| {
            // 两条上半弧恰有一个不同于原端点的交点，横坐标为 1/512。
            assert_eq!(candidate.point_count(), 5);
            let crossing = (0..candidate.point_count())
                .find(|&i| matches!(candidate.point(i), Some(Constructed(_))))
                .unwrap();
            assert_vertex(candidate, crossing, [r(1, 512), q((0, 1), true, (262_143, 262_144))]);
            let cap = event_embedding_capacity(candidate, cancel).unwrap();
            // T=91 时，候选 5314 位。两份比较暂存各 96016 字，两点输出为 2672 字。
            assert_eq!(cap.workspace_layout().capacity(), 194_704);
            check(candidate, false, cancel).unwrap();
            let mut indices = vec![0; cap.indices_layout().capacity()];
            let mut workspace = vec![0; cap.workspace_layout().capacity() - 1];
            let short = EventEmbeddingStorage { indices: &mut indices, workspace: &mut workspace };
            assert_eq!(
                verify_event_embedding(candidate, &input, short, cancel).err().unwrap().code,
                ErrorCode::RepresentationCapacityExceeded,
            );
        });
        merge(&input, &[], |candidate| {
            assert_eq!(check(candidate, false, cancel).unwrap_err().code, ErrorCode::CandidateRejected);
        });
        let limit = 16 * 1024 * 1024;
        let ledger = cosmos_runtime::ResourceLedger::new(0, 0, limit, limit).unwrap();
        crate::with_complete_contour_events(&input, input.len(), [12, 12], &ledger, cancel, |complete| {
            assert!(complete.events().qualified_contours().is_some());
            assert_eq!(complete.events().point_count(), 5);
            let checked = crate::check_complete_event_embedding(complete, &input, &ledger, cancel)?;
            assert!(core::ptr::eq(checked.events(), complete.events()));
            Ok(())
        }).unwrap();
        assert_eq!(ledger.snapshot().used, 0);
    });
}

#[test]
fn same_carrier_overlaps_preserve_both_directions_and_empty_batch_is_valid() {
    fragments(
        [
            arc([0, 0, 4], [0, -2], [0, 2], ArcDirection::Counterclockwise),
            arc([0, 0, 4], [2, 0], [0, -2], ArcDirection::Clockwise),
            line([0, 1, -3], [-3, 3], [0, 3]),
            line([0, -2, 6], [3, 3], [-2, 3]),
        ],
        |sources| {
            let input = each_open(&sources);
            merge(&input, &[], |candidate| {
                check(candidate, false, CancellationToken::empty()).unwrap();
            });
            merge(&input[2..], &[], |candidate| {
                check(candidate, false, CancellationToken::empty()).unwrap();
            });
        },
    );
    merge(&[], &[], |candidate| {
        check(candidate, false, CancellationToken::empty()).unwrap();
    });
}

#[test]
fn insufficient_index_capacity_and_cancellation_cannot_issue_a_fact() {
    fragments([line([0, 1, 0], [-2, 0], [2, 0])], |sources| {
        let input = each_open(&sources);
        merge(&input, &[], |candidate| {
            assert_eq!(
                check(candidate, true, CancellationToken::empty())
                    .unwrap_err()
                    .code,
                ErrorCode::RepresentationCapacityExceeded
            );
            let state = CancellationState::new();
            state.request_cancel();
            assert_eq!(
                check(candidate, true, state.token()).unwrap_err().code,
                ErrorCode::Cancelled
            );
        });
    });
}
