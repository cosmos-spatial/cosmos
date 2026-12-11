use super::{WORKING_SET_LIMIT, borrowed_bytes, control::union_control_bytes, run};
use crate::{
    PublishedSupport, SupportCarrier, SupportIntersectionDimension::PointsOnly,
    event_merge_support::{arc, line}, intersection_dimension_published_supports,
    support_intersection::{regular::tests::{assert_derived_sources, edge_endpoints, integer_point}, tests::publish},
    union_published_supports,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::{ArcDirection::Counterclockwise as CCW, SourceDirection::Forward};
use cosmos_numeric::{IntegerSign, QuadraticBranch};
use cosmos_runtime::{LedgerState, ResourceLedger};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn regular_union_overlaps_once_and_preserves_both_operand_roles() {
    let a = publish([line([0, 1, 0], [0, 0], [4, 0])]);
    let b = publish([line([0, -2, 0], [7, 0], [2, 0])]);
    for (first, second, first_id, second_id) in [(&a, &b, 0, 1), (&b, &a, 1, 0)] {
        let result = union_published_supports(first, second, TOKEN).unwrap();
        assert_eq!((result.edge_count(), result.point_count()), (1, 2));
        assert_eq!(edge_endpoints(&result, 0), [[0, 0], [7, 0]]);
        assert_derived_sources(&result, 2);
        assert_eq!(result.edge(0).unwrap().subinterval_count(), 3);
        let positions = [[0, 2], [2, 4], [4, 7]];
        for (piece, ids) in [&[first_id][..], &[0, 1], &[second_id]].into_iter().enumerate() {
            let actual = result.subinterval(0, piece).unwrap();
            assert_eq!(actual.endpoints.map(integer_point), positions[piece].map(|x| [x, 0]));
            assert_sources(&result, 0, piece, ids);
        }
    }
}

#[test]
fn regular_union_counts_frozen_edges_including_both_alias_roles() {
    let a = publish([
        line([0, 1, 0], [5, 0], [7, 0]),
        line([0, 1, 0], [0, 0], [2, 0]),
        line([0, 1, 0], [7, 0], [5, 0]),
    ]);
    let empty = publish([]);
    assert_eq!((a.edge_count(), a.source_count()), (2, 3));
    assert_eq!(borrowed_bytes(&a, &a).unwrap(), a.borrowed_bytes().unwrap());
    for (first, second, alias) in [(&a, &empty, false), (&empty, &a, false), (&a, &a, true)] {
        let result = union_published_supports(first, second, TOKEN).unwrap();
        assert_eq!((result.edge_count(), result.point_count()), (2, 4));
        assert_eq!(edge_endpoints(&result, 0), [[0, 0], [2, 0]]);
        assert_eq!(edge_endpoints(&result, 1), [[5, 0], [7, 0]]);
        assert_derived_sources(&result, if alias { 4 } else { 2 });
        for edge in 0..2 {
            assert_eq!(result.edge(edge).unwrap().subinterval_count(), 1);
            let alias_ids = [edge, 2 + edge];
            assert_sources(&result, edge, 0, if alias { &alias_ids } else { &alias_ids[..1] });
        }
    }
    let result = union_published_supports(&empty, &empty, TOKEN).unwrap();
    assert_eq!((result.edge_count(), result.point_count()), (0, 0));
    assert_derived_sources(&result, 0);
}

#[test]
fn regular_union_preserves_a_common_line_arc_tangent_vertex() {
    let a = publish([line([0, 1, -1], [-2, 1], [2, 1])]);
    let b = publish([arc([0, 0, 1], [1, 0], [-1, 0], CCW)]);
    let result = union_published_supports(&a, &b, TOKEN).unwrap();
    assert_eq!((result.edge_count(), result.point_count()), (4, 5));
    assert_derived_sources(&result, 2);
    let junction = (0..result.point_count()).find(|&i| integer_point(result.point(i).unwrap()) == [0, 1]).unwrap();
    let mut on_each_carrier = [0, 0];
    for i in 0..result.edge_count() {
        let edge = result.edge(i).unwrap();
        assert!(edge.endpoints.contains(&junction));
        assert_eq!(edge.subinterval_count(), 1);
        let source = match edge.carrier {
            SupportCarrier::Line { .. } => 0,
            SupportCarrier::Circle { .. } => 1,
        };
        assert_sources(&result, i, 0, &[source]);
        on_each_carrier[source] += 1;
    }
    assert_eq!(on_each_carrier, [2, 2]);
}

#[test]
fn regular_union_full_circle_keeps_exact_anchors_and_is_reusable() {
    let result = {
        let a = publish([arc([2, -3, 2], [3, -2], [1, -2], CCW)]);
        let b = publish([arc([2, -3, 2], [1, -2], [3, -2], CCW)]);
        union_published_supports(&a, &b, TOKEN).unwrap()
    };
    let probe = publish([line([0, 1, 3], [0, -3], [4, -3])]);
    let reused = union_published_supports(&publish([]), &result, TOKEN).unwrap();
    for support in [&result, &reused] {
        assert_eq!((support.edge_count(), support.point_count()), (2, 2));
        assert_derived_sources(support, 2);
        for point in 0..2 {
            let [x, y] = support.point(point).unwrap().0;
            let (branch, radicand) = x.radical().unwrap();
            assert!(matches!((point, branch), (0, QuadraticBranch::Negative) | (1, QuadraticBranch::Positive)));
            assert!(matches!(x.center().sign(), IntegerSign::Positive));
            assert_eq!((x.center().numerator_limbs(), x.center().denominator_limbs()), (&[2][..], &[1][..]));
            assert_eq!((radicand.numerator_limbs(), radicand.denominator_limbs()), (&[2][..], &[1][..]));
            assert!(y.radical().is_none() && matches!(y.center().sign(), IntegerSign::Negative));
            assert_eq!((y.center().numerator_limbs(), y.center().denominator_limbs()), (&[3][..], &[1][..]));
            let edge = support.edge(point).unwrap();
            assert!(matches!(edge.carrier, SupportCarrier::Circle { .. }));
            assert_eq!(edge.endpoints, [point, 1 - point]);
        }
        assert_eq!(intersection_dimension_published_supports(support, &probe, TOKEN).unwrap(), PointsOnly);
    }
    // 北侧原弧位于上半圆规范边内部，下侧原弧跨过两个新锚点。
    assert_eq!(result.edge(0).unwrap().subinterval_count(), 1);
    assert_sources(&result, 0, 0, &[1]);
    assert_eq!(result.edge(1).unwrap().subinterval_count(), 3);
    for (piece, source) in [1, 0, 1].into_iter().enumerate() {
        assert_sources(&result, 1, piece, &[source]);
    }
}

#[test]
fn regular_union_releases_working_set_on_budget_failure_and_late_cancel() {
    let a = publish([line([0, 1, 0], [0, 0], [4, 0])]);
    let b = publish([line([0, 1, 0], [2, 0], [7, 0])]);
    let borrowed = borrowed_bytes(&a, &b).unwrap();
    let exit = union_control_bytes().unwrap();
    let ledger = |limit| ResourceLedger::new(borrowed, exit, limit, limit).unwrap();

    let success = ledger(WORKING_SET_LIMIT);
    let result = run([&a, &b], &success, TOKEN, || {}).unwrap();
    assert_eq!(result.edge_count(), 1);
    let finished = success.snapshot();
    assert_eq!((finished.state, finished.pending), (LedgerState::ClosedWithResult, 0));
    assert!(finished.high_water > borrowed + finished.used && finished.used > exit);
    let tight = ledger(finished.high_water - 1);
    let error = run([&a, &b], &tight, TOKEN, || panic!("超额不可提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);

    let cancel = CancellationState::new();
    let cancelled = ledger(WORKING_SET_LIMIT);
    let error = run([&a, &b], &cancelled, cancel.token(), || {
        let prepared = cancelled.snapshot();
        assert_eq!((prepared.state, prepared.used, prepared.pending), (LedgerState::Open, finished.used, 0));
        assert_eq!(prepared.borrowed, borrowed);
        cancel.request_cancel();
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    for ledger in [&tight, &cancelled] {
        let end = ledger.snapshot();
        assert_eq!((end.state, end.used, end.pending, end.borrowed), (LedgerState::Sealed, exit, 0, borrowed));
        assert!(end.high_water > borrowed + exit);
    }
    assert_eq!(union_published_supports(&a, &a, cancel.token()).err().unwrap().code, ErrorCode::Cancelled);
}

fn assert_sources(result: &PublishedSupport, edge: usize, piece: usize, ids: &[usize]) {
    let piece = result.subinterval(edge, piece).unwrap();
    let mut sources = piece.sources().collect::<Vec<_>>();
    sources.sort_unstable_by_key(|&(id, _)| id);
    assert!(sources.into_iter().eq(ids.iter().copied().map(|i| (i, Forward))));
}
