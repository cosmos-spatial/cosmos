use core::cmp::Ordering::Equal;
use cosmos_api::{
    ArcDirection::Counterclockwise, CircleTraversal, Point, RawPoint32, RouteDomain::{Loop, Travel},
    RouteParameter, RoutePiece::{Arc, Circle, Line}, route_nearest_to,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn lap() -> CircleTraversal {
    CircleTraversal { center: p(0, 0), start: p(5, 0), direction: Counterclockwise }
}

#[test]
fn one_radial_foot_can_mean_two_travel_instants_or_one_periodic_visit() {
    let path = [Circle(lap())];
    for (domain, n) in [(Travel, 2), (Loop, 1)] {
        let result = route_nearest_to(&path, domain, p(7, 0));
        assert!(result.is_ok(), "最近径向足点应还原到原行程");
        let result = result.unwrap();
        assert_eq!(result.len(), n);
        for i in 0..n {
            let v = result.get(i).unwrap();
            assert!(v.is_singleton() && !v.wraps() && !v.is_full_loop());
            assert_eq!(v.start().feet().compare_distance_nm(2).unwrap(), Equal);
            assert_eq!(v.start().point().compare_nm([5, 0]).unwrap(), [Equal, Equal]);
            assert_eq!(v.start().incoming().is_some(), domain == Loop);
            let RouteParameter::Circular(t) = v.start().position().parameter else { panic!("应为整周") };
            assert_eq!(t.chart_index(), if i == 0 { 0 } else { 3 });
        }
    }
}

use cosmos_api::{
    ArcDirection::Clockwise, CancellationState, DirectedFragment, ErrorCode, RouteNearestInterval,
    route_nearest_to_with_cancel,
};

fn single(v: RouteNearestInterval, piece: u32, xy: [i64; 2]) {
    assert!(v.is_singleton() && !v.wraps() && !v.is_full_loop());
    assert_eq!(v.start().position().piece, piece);
    assert_eq!(v.start().point().compare_nm(xy).unwrap(), [Equal, Equal]);
}

#[test]
fn the_last_marker_can_be_an_isolated_antipode() {
    for direction in [Counterclockwise, Clockwise] {
        let path = [Circle(CircleTraversal { direction, ..lap() })];
        let nearest = route_nearest_to(&path, Loop, p(-7, 0)).unwrap();
        assert_eq!(nearest.len(), 1);
        let v = nearest.get(0).unwrap();
        single(v, 0, [-5, 0]);
        assert!(v.start().incoming().is_none());
        let RouteParameter::Circular(t) = v.start().position().parameter else { panic!("缺少圆周位置") };
        assert_eq!(t.chart_index(), 1);
        assert_eq!(t.compare_ratio(1, 1).unwrap(), Equal);
    }
}

fn quarter() -> DirectedFragment {
    DirectedFragment::Arc {
        start: [5, 0], end: [0, 5], center: [0, 0], direction: Counterclockwise,
    }
}

#[test]
fn a_radial_point_and_a_projection_win_on_different_queries() {
    let path = [Arc(quarter()), Line([p(0, 5), p(-10, 5)])];
    let arc = route_nearest_to(&path, Travel, p(6, 8)).unwrap();
    assert_eq!(arc.len(), 1);
    single(arc.get(0).unwrap(), 0, [3, 4]);
    let RouteParameter::Circular(t) = arc.get(0).unwrap().start().position().parameter
        else { panic!("缺失径向足点") };
    assert_eq!(t.compare_ratio(1, 2).unwrap(), Equal);
    let segment = route_nearest_to(&path, Travel, p(-3, 1)).unwrap();
    assert_eq!(segment.len(), 1);
    single(segment.get(0).unwrap(), 1, [-3, 5]);
    let RouteParameter::Line(t) = segment.get(0).unwrap().start().position().parameter
        else { panic!("缺失投影") };
    assert_eq!(t.compare_ratio(3, 10).unwrap(), Equal);
}

#[test]
fn two_nearest_arc_endpoints_are_distinct_and_one_is_a_join() {
    let path = [Arc(quarter()), Line([p(0, 5), p(0, 7)])];
    let nearest = route_nearest_to(&path, Travel, p(-5, -5)).unwrap();
    assert_eq!(nearest.len(), 2);
    single(nearest.get(0).unwrap(), 0, [5, 0]);
    let end = nearest.get(1).unwrap();
    single(end, 1, [0, 5]);
    let arrival = end.start().incoming().unwrap();
    assert_eq!(arrival.piece, 0);
    let RouteParameter::Circular(t) = arrival.parameter else { panic!("前片为圆弧") };
    assert_eq!(t.compare_ratio(1, 1).unwrap(), Equal);
    assert!(nearest.get(2).is_none());
}

#[test]
fn all_concentric_arcs_and_stationary_pieces_form_one_full_component() {
    let path = [
        Arc(quarter()), Line([p(0, 5); 2]),
        Arc(DirectedFragment::Arc {
            start: [0, 5], end: [5, 0], center: [0, 0], direction: Counterclockwise,
        }),
        Circle(lap()),
    ];
    for domain in [Loop, Travel] {
        let nearest = route_nearest_to(&path, domain, p(0, 0)).unwrap();
        assert_eq!(nearest.len(), 1);
        let v = nearest.get(0).unwrap();
        assert!(!v.is_singleton());
        assert_eq!((v.wraps(), v.is_full_loop()), (domain == Loop, domain == Loop));
        assert_eq!(v.end().position().piece, if domain == Loop { 0 } else { 3 });
        assert_eq!(v.start().feet().compare_distance_nm(5).unwrap(), Equal);
        assert_eq!(v.end().feet().compare_distance_nm(5).unwrap(), Equal);
    }
}

#[test]
fn a_periodic_run_spans_the_last_lap_and_the_initial_dwell() {
    let a = p(5, 0);
    let b = p(6, 0);
    let path = [Line([a, a]), Line([a, b]), Line([b, a]), Circle(lap())];
    let closed = route_nearest_to(&path, Loop, p(0, 0)).unwrap();
    assert_eq!(closed.len(), 1);
    let v = closed.get(0).unwrap();
    assert!(v.wraps() && !v.is_full_loop() && !v.is_singleton());
    assert_eq!((v.start().position().piece, v.end().position().piece), (3, 1));
    assert_eq!(v.start().incoming().unwrap().piece, 2);
    assert_eq!(v.end().incoming().unwrap().piece, 0);
    let travel = route_nearest_to(&path, Travel, p(0, 0)).unwrap();
    assert_eq!(travel.len(), 2);
    assert!(travel.iter().all(|t| !t.is_singleton() && !t.wraps()));
}

#[test]
fn repeated_crossings_and_stationary_zero_distance_remain_separate() {
    let a = p(-5, 0);
    let b = p(5, 0);
    let zero = p(0, 0);
    let path = [Line([a, b]), Line([b, zero]), Line([zero; 2]), Line([zero, b]), Line([b, a])];
    let result = route_nearest_to(&path, Loop, zero).unwrap();
    assert_eq!(result.len(), 3);
    single(result.get(0).unwrap(), 0, [0, 0]);
    single(result.get(2).unwrap(), 4, [0, 0]);
    let stop = result.get(1).unwrap();
    assert!(!stop.is_singleton() && !stop.wraps());
    assert_eq!((stop.start().position().piece, stop.end().position().piece), (2, 3));
    assert_eq!(stop.start().feet().compare_distance_nm(0).unwrap(), Equal);
}

#[test]
fn one_square_nanometre_difference_near_the_p0_limit_is_not_a_tie() {
    let m = 1_000_000_000;
    let a = p(m, 1);
    let b = p(m, 0);
    let path = [Line([a, a]), Line([a, b])];
    let result = route_nearest_to(&path, Travel, p(-m, 0)).unwrap();
    assert_eq!(result.len(), 1);
    let best = result.get(0).unwrap();
    single(best, 1, [i64::from(m), 0]);
    assert_eq!(best.start().feet().compare_distance_nm(2_000_000_000).unwrap(), Equal);
}

#[test]
fn the_global_minimum_keeps_both_a_line_and_a_circular_interior() {
    // 两片的内部各有一个最近点，连接段的每一点都更远。
    let path = [
        Line([p(-5, 5), p(5, 5)]),
        Line([p(5, 5), p(15, 10)]),
        Arc(DirectedFragment::Arc {
            start: [15, 10], end: [15, -10], center: [15, 0], direction: Counterclockwise,
        }),
    ];
    let result = route_nearest_to(&path, Travel, p(0, 0)).unwrap();
    assert_eq!(result.len(), 2);
    single(result.get(0).unwrap(), 0, [0, 5]);
    single(result.get(1).unwrap(), 2, [5, 0]);
}

#[test]
fn invalid_domain_and_a_cancelled_call_never_publish_a_winner() {
    let piece = Line([p(1, 0), p(2, 0)]);
    let reference = p(0, 0);
    let err = route_nearest_to(&[piece, piece], Travel, reference).err().unwrap();
    assert_eq!((err.code, err.input_index), (ErrorCode::ContractMismatch, Some(1)));
    assert!(route_nearest_to(&[piece], Loop, reference).is_err());
    assert!(route_nearest_to(&[], Travel, reference).is_err());
    let state = CancellationState::new();
    state.request_cancel();
    let err = route_nearest_to_with_cancel(&[piece], Travel, reference, state.token()).err().unwrap();
    assert_eq!(err.code, ErrorCode::Cancelled);
}
