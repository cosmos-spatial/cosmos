#[allow(dead_code, unused_imports)]
mod pair_support;

use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::*;
use pair_support::{
    CCW,
    Kind::{Arc, Line},
    TOKEN, assert_point, assert_rational_pair, both_fail, fragments, p, q, r,
};

const INVALID: ErrorCode = ErrorCode::InternalInvariantViolation;

#[test]
fn empty_carriers_do_not_bypass_any_fragment_qualification() {
    let parallel = [(0, 1), (1, 1), (0, 1), (0, 1), (1, 1), (-1, 1)];
    for endpoints in [
        [p(-1, 0), p(1, 0), p(0, 1), p(1, 0)],
        [p(-1, 0), p(1, 0), p(0, 1), p(0, 1)],
    ] {
        fragments(parallel, endpoints, [Line; 2], |[a, b]| {
            let capacity = fragment_pair_capacity(a, b, 3, 3).unwrap();
            both_fail([a, b], &capacity, TOKEN, INVALID);
        });
    }

    let concentric = [(0, 1), (0, 1), (1, 1), (0, 1), (0, 1), (5, 1)];
    let invalid_domain = [q((0, 1), true, (2, 1)), q((0, 1), true, (3, 1))];
    for endpoints in [
        [p(1, 0), p(0, 1), p(1, 2), invalid_domain],
        [p(1, 0), p(0, 1), p(1, 2), p(1, 2)],
        [p(1, 0), p(0, 1), p(1, 2), p(2, 2)],
    ] {
        fragments(concentric, endpoints, [Arc(CCW); 2], |[a, b]| {
            let capacity = fragment_pair_capacity(a, b, 3, 3).unwrap();
            both_fail([a, b], &capacity, TOKEN, INVALID);
        });
    }
    let nonpositive = [(0, 1), (0, 1), (1, 1), (0, 1), (0, 1), (-1, 1)];
    fragments(
        nonpositive,
        [p(1, 0), p(0, 1), p(1, 0), p(0, 1)],
        [Arc(CCW); 2],
        |[a, b]| {
            let capacity = fragment_pair_capacity(a, b, 3, 3).unwrap();
            both_fail([a, b], &capacity, TOKEN, INVALID);
        },
    );
}

#[test]
fn planned_buffers_are_checked_and_cancel_precedes_preflight() {
    let carriers = [(0, 1), (1, 1), (0, 1), (4, 1), (0, 1), (0, 1)];
    fragments(
        carriers,
        [p(-4, 0), p(4, 0), p(0, -4), p(0, 4)],
        [Line; 2],
        |[a, b]| {
            let capacity = fragment_pair_capacity(a, b, 3, 3).unwrap();
            let work_len = capacity.workspace_layout().capacity();
            let out_len = capacity.output_layout().capacity();
            let pred_len = capacity.predicate_workspace_layout().capacity();
            assert_eq!(pred_len, work_len + out_len);
            let mut work = vec![123; pred_len];
            let mut out = vec![456; out_len];
            for (w, o) in [(work_len - 1, out_len), (work_len, out_len - 1)] {
                let bad = fragment_pair_intersection(
                    a,
                    b,
                    &mut work[..w],
                    &mut out[..o],
                    &capacity,
                    TOKEN,
                );
                assert_eq!(bad.err().unwrap().code, INVALID);
            }
            let short = fragments_intersect(a, b, &mut work[..pred_len - 1], &capacity, TOKEN);
            assert_eq!(short.err().unwrap().code, INVALID);
            assert!(work.iter().all(|word| *word == 123));
            assert!(out.iter().all(|word| *word == 456));

            let state = CancellationState::new();
            state.request_cancel();
            let cancelled =
                fragment_pair_intersection(a, b, &mut [], &mut [], &capacity, state.token());
            assert_eq!(cancelled.err().unwrap().code, ErrorCode::Cancelled);
            let cancelled = fragments_intersect(a, b, &mut [], &capacity, state.token());
            assert_eq!(cancelled.err().unwrap().code, ErrorCode::Cancelled);

            assert!(fragments_intersect(a, b, &mut work, &capacity, TOKEN).unwrap());
            let complete =
                fragment_pair_intersection(a, b, &mut work, &mut out, &capacity, TOKEN).unwrap();
            assert_eq!(complete.len(), 1);
        },
    );
}

#[test]
fn h_and_e_are_independent_and_capacity_is_bound_to_pair_family() {
    let line_circles = [(0, 1), (1, 1), (0, 1), (0, 1), (0, 1), (1, 1)];
    fragments(
        line_circles,
        [p(0, 0), [r(1, 8), r(0, 1)], p(1, 0), p(-1, 0)],
        [Line, Arc(CCW)],
        |[a, b]| {
            let bad_e = fragment_pair_capacity(a, b, 1, 3).unwrap();
            both_fail([a, b], &bad_e, TOKEN, INVALID);
            let good = fragment_pair_capacity(a, b, 1, 4).unwrap();
            assert!(
                !fragments_intersect(
                    a,
                    b,
                    &mut vec![0; good.predicate_workspace_layout().capacity()],
                    &good,
                    TOKEN
                )
                .unwrap()
            );
            let other_family = fragment_pair_capacity(b, b, 12, 12).unwrap();
            both_fail([a, b], &other_family, TOKEN, INVALID);
            for (h, e) in [(u64::MAX, 1), (1, u64::MAX)] {
                assert_eq!(
                    fragment_pair_capacity(a, b, h, e).err().unwrap().code,
                    ErrorCode::RepresentationCapacityExceeded
                );
            }
            assert_eq!(
                fragment_pair_capacity(a, b, 0, 1).err().unwrap().code,
                INVALID
            );
        },
    );
    let lines = [(0, 1), (-4, 1), (0, 1), (1, 1), (0, 1), (0, 1)];
    fragments(
        lines,
        [p(-1, 0), p(1, 0), p(0, -1), p(0, 1)],
        [Line; 2],
        |[a, b]| {
            let bad_h = fragment_pair_capacity(a, b, 2, 1).unwrap();
            both_fail([a, b], &bad_h, TOKEN, INVALID);
        },
    );
}

#[test]
fn storage_branches_allow_inputs_or_output_to_end_independently() {
    let crossed = [(0, 1), (1, 1), (0, 1), (1, 1), (0, 1), (0, 1)];
    // 两个 8H+7=15 位的有理输出槽各两字。输入、容量和临时区随回调终止。
    let mut output = [0; 4];
    let points = fragments(
        crossed,
        [p(-1, 0), p(1, 0), p(0, -1), p(0, 1)],
        [Line; 2],
        |[a, b]| {
            let capacity = fragment_pair_capacity(a, b, 1, 1).unwrap();
            let mut work = vec![0; capacity.workspace_layout().capacity()];
            let result =
                fragment_pair_intersection(a, b, &mut work, &mut output, &capacity, TOKEN).unwrap();
            let FragmentIntersectionStorage::Points(points) = result.into_storage() else {
                panic!("交点应借独立输出");
            };
            points
        },
    );
    assert_rational_pair(points.get(0).unwrap(), (0, 1), (0, 1));

    let same = [(0, 1), (1, 1), (0, 1), (0, 1), (-1, 1), (0, 1)];
    fragments(
        same,
        [p(-1, 0), p(1, 0), p(0, 0), p(2, 0)],
        [Line; 2],
        |[a, b]| {
            let overlap = {
                let capacity = fragment_pair_capacity(a, b, 1, 2).unwrap();
                let mut work = vec![0; capacity.workspace_layout().capacity()];
                let mut output = vec![0; capacity.output_layout().capacity()];
                let result =
                    fragment_pair_intersection(a, b, &mut work, &mut output, &capacity, TOKEN)
                        .unwrap();
                let FragmentIntersectionStorage::Overlap(overlap) = result.into_storage() else {
                    panic!("重叠应只借原始输入");
                };
                overlap
            };
            let Some(OverlapComponent::Segment(segment)) = overlap.get(0) else {
                panic!("应取得公共闭线段")
            };
            let [a, b] = segment.endpoints();
            assert_point(a, p(0, 0));
            assert_point(b, p(1, 0));
        },
    );
}
