use super::{WORKING_SET_LIMIT, boundary_support_published_region, control_bytes, run};
use crate::{
    PublishedRegion, PublishedRegionGeometry, boolean_published_regions,
    event_merge_support::{each_open, fragments, line}, fixture::circle, publish_raw_directed_region,
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::{
    ArcDirection::{Clockwise, Counterclockwise}, ContourClosure::Closed, ContourInput,
    MaterialBooleanOperation::Intersection, SourceDirection::{Forward, Reverse},
};
use cosmos_numeric::{IntegerSign, QuadraticBranch::{Negative, Positive}};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole};
use cosmos_runtime::{LedgerState, ResourceLedger};
use cosmos_support_checker::{SupportCarrier, SupportPoint, isolated_contacts_published_supports, publish_raw_support};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn pad() -> PublishedRegion {
    let [a, b] = circle(0, 4, Counterclockwise);
    let [c, d] = circle(0, 2, Clockwise);
    fragments([a, b, c, d], |sources| {
        publish_raw_directed_region(&[
            ContourInput { fragments: &sources[..2], closure: Closed },
            ContourInput { fragments: &sources[2..], closure: Closed },
        ], TOKEN).unwrap()
    })
}

#[test]
fn boundary_support_keeps_the_two_closed_walks_of_an_annular_pad() {
    let input = pad();
    let result = boundary_support_published_region(&input, TOKEN).unwrap();
    assert_eq!((result.contour_count(), result.source_count(), result.edge_count(), result.point_count()), (2, 4, 4, 4));
    let mut next_id = 0;
    let mut expected = Vec::new();
    for contour in 0..input.walk_count() {
        let walk = input.walk(contour).unwrap();
        let len = walk.edge_count();
        assert_eq!(len, 2);
        for (position, edge) in walk.edges().enumerate() {
            let source = result.source(next_id + position).unwrap();
            assert_eq!((source.contour, source.fragment, source.closure), (contour, position, Closed));
            assert_eq!(source.previous, Some(next_id + (position + len - 1) % len));
            assert_eq!(source.next, Some(next_id + (position + 1) % len));
            let edge = input.edge(edge).unwrap();
            let PublishedRegionGeometry::Arc { radius_squared, direction, .. } = edge.geometry else {
                panic!("圆环的游走应只含解析圆弧");
            };
            let (radius, expected_direction) = match input.component(edge.right_component).unwrap().kind {
                Exterior => (16, Counterclockwise),
                Hole => (4, Clockwise),
                _ => panic!("边的右侧应为孔或外部"),
            };
            assert!(matches!((direction, expected_direction),
                (Clockwise, Clockwise) | (Counterclockwise, Counterclockwise)));
            assert_eq!(radius_squared.numerator_limbs(), [radius]);
            let endpoints = edge.endpoints.map(|id| input.point(id).unwrap().0.map(|coordinate| {
                assert!(coordinate.radical().is_none());
                let value = coordinate.center();
                integer(value.sign(), value.numerator_limbs(), value.denominator_limbs())
            }));
            expected.push((radius, direction, endpoints));
        }
        next_id += len;
    }
    let mut seen = [false; 4];
    for edge_id in 0..result.edge_count() {
        let edge = result.edge(edge_id).unwrap();
        let SupportCarrier::Circle { radius_squared, .. } = edge.carrier else { panic!("边界圆弧应保留圆载体") };
        assert_eq!(edge.subinterval_count(), 1);
        let interval = result.subinterval(edge_id, 0).unwrap();
        let sources: Vec<_> = interval.sources().collect();
        let &[(number, direction)] = sources.as_slice() else { panic!("半圆应只对应一条输入边") };
        assert!(!seen[number]);
        seen[number] = true;
        let (radius, original_direction, endpoints) = expected[number];
        assert_eq!(radius_squared.numerator_limbs(), [radius]);
        let actual = interval.endpoints.map(integer_point);
        match (original_direction, direction) {
            (Counterclockwise, Forward) => assert_eq!(actual, endpoints),
            (Clockwise, Reverse) => assert_eq!(actual, [endpoints[1], endpoints[0]]),
            _ => panic!("规范边的有向来源须与冻结的真实弧向一致"),
        }
    }
    assert!(seen.into_iter().all(|item| item));
}

#[test]
fn boundary_support_outlives_its_region_and_intersects_the_centerline() {
    let boundary = boundary_support_published_region(&pad(), TOKEN).unwrap();
    let probe = fragments([line([0, 1, 0], [-5, 0], [5, 0])], |segments| {
        publish_raw_support(&each_open(&segments), TOKEN).unwrap()
    });
    let contacts = isolated_contacts_published_supports(&boundary, &probe, TOKEN).unwrap();
    drop((boundary, probe));
    assert_eq!(contacts.point_count(), 4);
    for (i, x) in [-4, -2, 2, 4].into_iter().enumerate() {
        assert_eq!(integer_point(contacts.point(i).unwrap()), [x, 0]);
    }
}

#[test]
fn boundary_support_keeps_one_vertex_for_two_tangent_walks() {
    let [a, b] = circle(0, 2, Counterclockwise);
    let [c, d] = circle(4, 2, Counterclockwise);
    let input = fragments([a, b, c, d], |sources| {
        publish_raw_directed_region(&[
            ContourInput { fragments: &sources[..2], closure: Closed },
            ContourInput { fragments: &sources[2..], closure: Closed },
        ], TOKEN).unwrap()
    });
    assert_eq!(input.walk_count(), 2);
    let result = boundary_support_published_region(&input, TOKEN).unwrap();
    let vertices: Vec<_> = (0..result.point_count()).map(|id| integer_point(result.point(id).unwrap())).collect();
    assert_eq!(vertices, [[-2, 0], [2, 0], [6, 0]]);
    assert_eq!((result.edge_count(), result.source_count()), (4, 4));
    let mut visits = [0; 2];
    for id in 0..result.edge_count() {
        let edge = result.edge(id).unwrap();
        assert!(edge.endpoints.contains(&1));
        assert_eq!(edge.subinterval_count(), 1);
        let interval = result.subinterval(id, 0).unwrap();
        let sources: Vec<_> = interval.sources().collect();
        let &[(number, Forward)] = sources.as_slice() else { panic!("每半圆应保留一条正向来源") };
        visits[result.source(number).unwrap().contour] += 1;
    }
    assert_eq!(visits, [2, 2]);
}

#[test]
fn boundary_support_reborrows_exact_quadratic_ends() {
    let disk = |x| fragments(circle(x, 2, Counterclockwise), |sources| {
        publish_raw_directed_region(&[ContourInput { fragments: &sources, closure: Closed }], TOKEN).unwrap()
    });
    let lens = boolean_published_regions(&disk(0), &disk(2), Intersection, TOKEN).unwrap();
    let boundary = boundary_support_published_region(&lens, TOKEN).unwrap();
    drop(lens);
    assert_eq!((boundary.contour_count(), boundary.edge_count(), boundary.point_count()), (1, 2, 2));
    for (i, branch) in [Negative, Positive].into_iter().enumerate() {
        let [x, y] = boundary.point(i).unwrap().0;
        assert!(x.radical().is_none());
        assert_eq!(x.center().numerator_limbs(), [1]);
        assert_eq!(x.center().denominator_limbs(), [1]);
        assert!(matches!(x.center().sign(), IntegerSign::Positive));
        assert!(matches!(y.center().sign(), IntegerSign::Zero));
        let (actual, root) = y.radical().unwrap();
        assert!(matches!((actual, branch), (Negative, Negative) | (Positive, Positive)));
        assert_eq!(root.numerator_limbs(), [3]);
        assert_eq!(root.denominator_limbs(), [1]);
    }
}

#[test]
fn boundary_support_of_empty_region_has_no_sources() {
    let input = publish_raw_directed_region(&[], TOKEN).unwrap();
    let result = boundary_support_published_region(&input, TOKEN).unwrap();
    assert_eq!((result.contour_count(), result.source_count(), result.edge_count(), result.point_count()), (0, 0, 0, 0));
    assert!(result.source(0).is_none());
}

#[test]
fn boundary_support_releases_scratch_and_prepared_result_on_failure() {
    let input = pad();
    let borrowed = input.borrowed_bytes().unwrap();
    let exit = control_bytes().unwrap();
    let ledger = |limit| ResourceLedger::new(borrowed, exit, limit, limit).unwrap();
    let success = ledger(WORKING_SET_LIMIT);
    let result = run(&input, &success, TOKEN, || {}).unwrap();
    assert_eq!(result.edge_count(), 4);
    let finished = success.snapshot();
    assert_eq!((finished.state, finished.pending), (LedgerState::ClosedWithResult, 0));
    assert!(finished.used > exit && finished.high_water > borrowed + finished.used);

    let tight = ledger(finished.high_water - 1);
    let error = run(&input, &tight, TOKEN, || panic!("工作集超额不得进入提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    assert!(tight.snapshot().high_water > borrowed + exit);
    assert_released(&tight, exit);

    let cancelled = ledger(WORKING_SET_LIMIT);
    let signal = CancellationState::new();
    let error = run(&input, &cancelled, signal.token(), || {
        let pending = cancelled.snapshot();
        assert_eq!((pending.state, pending.used, pending.pending), (LedgerState::Open, finished.used, 0));
        signal.request_cancel();
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert_released(&cancelled, exit);
    let error = boundary_support_published_region(&input, signal.token()).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert_eq!(boundary_support_published_region(&input, TOKEN).unwrap().edge_count(), 4);
}

fn assert_released(ledger: &ResourceLedger, exit: u64) {
    let snapshot = ledger.snapshot();
    assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, exit, 0));
}

fn integer_point(point: SupportPoint<'_>) -> [i64; 2] {
    point.0.map(|coordinate| {
        assert!(coordinate.radical().is_none());
        let value = coordinate.center();
        integer(value.sign(), value.numerator_limbs(), value.denominator_limbs())
    })
}

fn integer(sign: IntegerSign, limbs: &[u32], denominator: &[u32]) -> i64 {
    assert_eq!(denominator, [1]);
    match (sign, limbs) {
        (IntegerSign::Zero, []) => 0,
        (IntegerSign::Positive, &[word]) => i64::from(word),
        (IntegerSign::Negative, &[word]) => -i64::from(word),
        _ => panic!("预期测试点为单字整数"),
    }
}
