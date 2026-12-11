use super::*;
use crate::{
    SupportCarrier, SupportRational,
    canonical_support_fixture::support,
    event_merge_support::{arc, each_open, fragments, line},
    fragment_candidates_support::with_measured_candidates,
};
use cosmos_foundation::CancellationState;
use cosmos_intersection::{ArcDirection::Counterclockwise, ContourClosure, ContourInput, SourceDirection};
use cosmos_numeric::{IntegerSign, QuadraticBranch};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

#[path = "publish_topology_test.rs"]
mod topology;
#[path = "publish_exact_test.rs"]
mod exact;

#[test]
fn frozen_support_rejects_an_omitted_crossing_from_the_authoritative_fragments() {
    let horizontal = line([0, 1, 0], [-3, 0], [3, 0]);
    let vertical = line([1, 0, -1], [1, 1], [1, 2]);
    fragments([horizontal, vertical], |disjoint| {
        let original = each_open(&disjoint);
        support(&original, |canonical| {
            let shape = encode::shape(canonical, TOKEN).unwrap();
            assert_eq!((shape.sources, shape.points, shape.edges, shape.pieces), (2, 4, 2, 2));
            let count = encode::encode(canonical, shape, None, TOKEN).unwrap();
            let mut words = vec![0; count];
            encode::encode(canonical, shape, Some(&mut words), TOKEN).unwrap();
            let bits = [2, 2];
            let plan = Plan::from_payload(shape, count, canonical.component_limit(), bits).unwrap();
            let ledger = ResourceLedger::new(0, 0, plan.peak().unwrap(), plan.peak().unwrap()).unwrap();
            verify(Payload { shape, words: &words }, &original, bits, &plan, &ledger, TOKEN).unwrap();

            // 同时更新稳定点和子区间端点，保留完整来源平铺、有效载体和各端点的入射。
            // 产生的候选缺少两条边在 (1,0) 的真实交点。
            let data = Payload { shape, words: &words };
            let top = |p: crate::SupportPoint<'_>| p.0.into_iter().all(|x| {
                x.radical().is_none() && x.center().numerator_limbs() == [1]
                    && matches!(x.center().sign(), IntegerSign::Positive)
            });
            let point = (0..shape.points).find(|&i| top(data.point(i).unwrap())).unwrap();
            let piece = (0..shape.pieces).find(|&i| top(data.piece(i).unwrap().endpoints[0])).unwrap();
            let y_sign = |record: usize| words[2 * shape.contours + record] as usize + 7;
            let point_sign = y_sign(point);
            let piece_sign = y_sign(shape.points + shape.edges + piece) + 1;
            assert_eq!([words[point_sign], words[piece_sign]], [1, 1]);
            words[point_sign] = 2;
            words[piece_sign] = 2;

            fragments([horizontal, line([1, 0, -1], [1, -1], [1, 2])], |crossing| {
                let authority = each_open(&crossing);
                let error = verify(Payload { shape, words: &words }, &authority, bits, &plan, &ledger, TOKEN).unwrap_err();
                assert_eq!(error.code, ErrorCode::CandidateRejected);
            });
            assert_eq!((ledger.snapshot().used, ledger.snapshot().pending), (0, 0));
        });
    });
}

fn with_candidate(
    contours: &[ContourInput<'_, '_, '_>],
    check: impl FnOnce(&CanonicalSupport<'_, '_, '_, '_>, &FragmentCandidates<'_, '_, '_, '_, '_>),
) {
    with_measured_candidates(contours, TOKEN, |batch| {
        support(contours, |candidate| check(candidate, batch));
    }).unwrap();
}

fn release_after_publish(
    contours: &[ContourInput<'_, '_, '_>],
) -> PublishedSupport {
    let mut result = None;
    with_candidate(contours, |candidate, batch| {
        let peak = support_publication_allocation_bytes(candidate, batch, TOKEN).unwrap();
        let ledger = ResourceLedger::new(17, 19, 36 + peak, 36 + peak).unwrap();
        result = Some(publish_canonical_support(candidate, batch, &ledger, TOKEN).unwrap());
        let state = ledger.snapshot();
        assert_eq!(state.state, LedgerState::ClosedWithResult);
        assert_eq!(state.pending, 0);
        assert_eq!(state.high_water, 36 + peak);
        assert!(state.used > state.exit);
    });
    result.unwrap()
}

fn assert_rational(value: SupportRational<'_>, n: i32) {
    let expected = if n == 0 { Vec::new() } else { vec![n.unsigned_abs()] };
    assert_eq!(value.numerator_limbs(), expected);
    assert_eq!(value.denominator_limbs(), [1]);
    match (value.sign(), n.cmp(&0)) {
        (IntegerSign::Negative, core::cmp::Ordering::Less) |
        (IntegerSign::Positive, core::cmp::Ordering::Greater) |
        (IntegerSign::Zero, core::cmp::Ordering::Equal) => (),
        _ => panic!("规范有理数符号不符"),
    }
}

#[test]
fn published_result_retains_exact_full_circle_after_input_and_ledger_drop() {
    let released = fragments([
        arc([2, -3, 2], [3, -2], [1, -2], Counterclockwise),
        arc([2, -3, 2], [1, -2], [3, -2], Counterclockwise),
    ], |input| release_after_publish(&each_open(&input)));
    assert_eq!((released.point_count(), released.edge_count()), (2, 2));
    for i in 0..2 {
        let [x, y] = released.point(i).unwrap().0;
        assert_rational(x.center(), 2);
        assert_rational(y.center(), -3);
        assert!(y.radical().is_none());
        let (branch, b) = x.radical().unwrap();
        assert_rational(b, 2);
        assert!(matches!((i, branch), (0, QuadraticBranch::Negative) | (1, QuadraticBranch::Positive)));
        let edge = released.edge(i).unwrap();
        assert_eq!(edge.endpoints, [i, 1 - i]);
        let SupportCarrier::Circle { h, k, radius_squared } = edge.carrier else { panic!("应为圆弧") };
        assert_rational(h, 2);
        assert_rational(k, -3);
        assert_rational(radius_squared, 2);
        assert!(edge.subinterval_count() > 0);
        assert!(released.subinterval(i, edge.subinterval_count()).is_none());
    }
    assert!(released.point(2).is_none());
    assert!(released.edge(2).is_none());
}

#[test]
fn reverse_retracing_and_original_neighbors_remain_available() {
    let released = fragments([
        line([0, 1, 0], [0, 0], [6, 0]),
        line([0, -2, 0], [6, 0], [0, 0]),
        line([0, 9, 0], [2, 0], [4, 0]),
    ], |input| release_after_publish(&[
        ContourInput { fragments: &input[..2], closure: ContourClosure::Closed },
        ContourInput { fragments: &input[2..], closure: ContourClosure::Open },
    ]));
    assert_eq!((released.contour_count(), released.source_count()), (2, 3));
    assert_eq!(released.edge(0).unwrap().subinterval_count(), 3);
    for (i, expected) in [[0, 2], [2, 4], [4, 6]].into_iter().enumerate() {
        let piece = released.subinterval(0, i).unwrap();
        for (point, value) in piece.endpoints.iter().zip(expected) {
            assert_rational(point.0[0].center(), value);
            assert_rational(point.0[1].center(), 0);
        }
        let mut claims = piece.sources().collect::<Vec<_>>();
        claims.sort_unstable_by_key(|claim| claim.0);
        let mut expected = vec![(0, SourceDirection::Forward), (1, SourceDirection::Reverse)];
        if i == 1 { expected.push((2, SourceDirection::Forward)); }
        assert_eq!(claims, expected);
    }
    for i in 0..2 {
        let source = released.source(i).unwrap();
        assert_eq!((source.contour, source.fragment), (0, i));
        assert!(matches!(source.closure, ContourClosure::Closed));
        assert_eq!((source.previous, source.next), (Some(1 - i), Some(1 - i)));
    }
    let source = released.source(2).unwrap();
    assert_eq!((source.contour, source.fragment), (1, 0));
    assert!(matches!(source.closure, ContourClosure::Open));
    assert_eq!((source.previous, source.next), (None, None));
    assert!(released.source(3).is_none());
}

#[test]
fn frozen_reversed_source_direction_cannot_be_changed() {
    assert_mutated_source_rejected(false);
}

#[test]
fn frozen_duplicate_claim_cannot_hide_an_omitted_occurrence() {
    assert_mutated_source_rejected(true);
}

fn assert_mutated_source_rejected(omit_reverse: bool) {
    fragments([
        line([0, 1, 0], [0, 0], [6, 0]),
        line([0, 1, 0], [6, 0], [0, 0]),
    ], |input| with_candidate(&each_open(&input), |candidate, batch| {
        let plan = Plan::new(candidate, batch, TOKEN).unwrap();
        let ledger = ResourceLedger::new(0, 0, plan.peak().unwrap(), plan.peak().unwrap()).unwrap();
        let result = publish(candidate, batch, &ledger, TOKEN, |words| {
            // 声明紧随此唯一子区间的两个有理点；从投影找出反向出现。
            let data = Payload { words, shape: plan.shape };
            let claims = data.piece(0)?.claims;
            let claim = claims.chunks_exact(2).position(|row| row == [1, 1]).unwrap();
            let offset = words.len() - claims.len() + 2 * claim;
            words[offset + 1] = 0;
            if omit_reverse { words[offset] = 0; }
            Ok(())
        });
        assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
        assert_eq!(ledger.snapshot().state, LedgerState::Sealed);
        assert_eq!(ledger.snapshot().used, 0);
    }));
}

#[test]
fn budget_cancellation_and_other_live_responsibilities_do_not_publish() {
    fragments([line([0, 1, 0], [0, 0], [1, 0])], |input| {
        with_candidate(&each_open(&input), |candidate, batch| {
            let peak = support_publication_allocation_bytes(candidate, batch, TOKEN).unwrap();
            let small = ResourceLedger::new(0, 0, peak - 1, peak - 1).unwrap();
            assert_eq!(publish_canonical_support(candidate, batch, &small, TOKEN).err().unwrap().code, ErrorCode::BudgetExceeded);
            assert_eq!(small.snapshot().high_water, 0);
            assert_eq!(small.snapshot().state, LedgerState::Sealed);

            let cancelled = ResourceLedger::new(0, 0, peak, peak).unwrap();
            let state = CancellationState::new();
            state.request_cancel();
            assert_eq!(publish_canonical_support(candidate, batch, &cancelled, state.token()).err().unwrap().code, ErrorCode::Cancelled);
            assert_eq!(cancelled.snapshot().state, LedgerState::Sealed);
            assert_eq!(cancelled.snapshot().high_water, 0);

            let inflight = ResourceLedger::new(0, 0, peak, peak).unwrap();
            let state = CancellationState::new();
            let result = publish(candidate, batch, &inflight, state.token(), |_| {
                state.request_cancel();
                Ok(())
            });
            assert_eq!(result.err().unwrap().code, ErrorCode::Cancelled);
            assert_eq!(inflight.snapshot().state, LedgerState::Sealed);
            assert_eq!(inflight.snapshot().used, 0);
            assert!(inflight.snapshot().high_water > 0);

            let busy = ResourceLedger::new(0, 0, peak, peak).unwrap();
            let live = BudgetedBuffer::try_allocate(&busy, BufferLayout::<u32>::for_capacity(1).unwrap()).unwrap();
            let before = busy.snapshot();
            assert_eq!(publish_canonical_support(candidate, batch, &busy, TOKEN).err().unwrap().code, ErrorCode::InternalInvariantViolation);
            assert_eq!(busy.snapshot(), before);
            drop(live);
            busy.seal().unwrap();
        });
    });
}

#[test]
fn equal_contours_at_distinct_addresses_are_rejected_before_allocation() {
    fragments([line([0, 1, 0], [0, 0], [1, 0])], |input| {
        let left = each_open(&input);
        let right = each_open(&input);
        assert!(!core::ptr::eq(left.as_slice(), right.as_slice()));
        with_candidate(&left, |candidate, bound_batch| {
            let peak = support_publication_allocation_bytes(candidate, bound_batch, TOKEN).unwrap();
            with_measured_candidates(&right, TOKEN, |other_batch| {
                let ledger = ResourceLedger::new(17, 19, 36 + peak, 36 + peak).unwrap();
                let error = publish_canonical_support(candidate, other_batch, &ledger, TOKEN).err().unwrap();
                assert_eq!(error.code, ErrorCode::CandidateRejected);
                let settled = ledger.snapshot();
                assert_eq!(settled.state, LedgerState::Sealed);
                assert_eq!((settled.used, settled.pending, settled.high_water), (19, 0, 36));
            }).unwrap();
        });
    });
}

#[test]
fn empty_result_is_publishable() {
    let result = release_after_publish(&[]);
    assert_eq!((result.point_count(), result.edge_count(), result.source_count()), (0, 0, 0));
}

#[test]
fn crossing_and_tangency_publish_all_mandatory_endpoints() {
    let crossed = fragments([
        line([0, 1, 0], [-2, 0], [2, 0]),
        line([1, 0, 0], [0, -2], [0, 2]),
    ], |input| release_after_publish(&each_open(&input)));
    assert_eq!((crossed.point_count(), crossed.edge_count()), (5, 4));
    for i in 0..4 { assert!(crossed.edge(i).unwrap().endpoints.contains(&2)); }
    let tangent = fragments([
        arc([0, 0, 25], [4, 3], [3, 4], Counterclockwise),
        line([1, 0, -5], [5, -1], [5, 1]),
        arc([0, 0, 25], [3, 4], [4, 3], Counterclockwise),
    ], |input| release_after_publish(&each_open(&input)));
    assert_eq!((tangent.point_count(), tangent.edge_count()), (4, 4));
    for i in 0..4 { assert!(tangent.edge(i).unwrap().endpoints.contains(&2)); }
}
