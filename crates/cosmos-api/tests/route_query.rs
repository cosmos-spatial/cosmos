use core::cmp::Ordering::{Equal, Greater};
use cosmos_api::{
    ArcDirection::Counterclockwise, CircleTraversal, ClearanceCondition, ClearanceObstacle,
    ClearanceSupport, Point, RawPoint32, RouteDomain::{Loop, Travel}, RoutePiece, route_clearance_profile,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn lap() -> RoutePiece {
    RoutePiece::Circle(CircleTraversal { center: p(0, 0), start: p(5, 0), direction: Counterclockwise })
}

fn target(x: i32, y: i32, threshold_nm: u32) -> ClearanceObstacle {
    ClearanceObstacle { support: ClearanceSupport::Point(p(x, y)), threshold_nm }
}

#[test]
fn arrival_uses_the_departure_group_at_the_periodic_seam() {
    let path = [lap()];
    let profile = route_clearance_profile(&path, Loop, target(5, 0, 0)).unwrap();
    let k = profile.get(0).unwrap();
    let loc = profile.locate(k.incoming().unwrap());
    assert!(loc.is_ok(), "闭环返回应命中出发事件");
    let loc = loc.unwrap();
    assert!(loc.is_event());
    assert_eq!((loc.group_index(), loc.relation()), (0, Equal));
}

#[test]
fn the_same_endpoint_may_bound_a_singleton_a_punctured_circle_or_the_whole_loop() {
    let path = [lap()];
    let profile = route_clearance_profile(&path, Loop, target(5, 0, 0)).unwrap();
    let k = profile.get(0).unwrap();
    for (condition, closed, wraps, full) in [
        (ClearanceCondition::Equal, true, false, false),
        (ClearanceCondition::StrictlyGreater, false, true, false),
        (ClearanceCondition::AtLeast, true, true, true),
    ] {
        let set = profile.feasible(condition);
        assert!(set.is_ok(), "闭环条件应交付精确分量");
        let set = set.unwrap();
        assert_eq!(set.len(), 1);
        let interval = set.get(0).unwrap();
        assert_eq!((interval.includes_start(), interval.includes_end()), (closed, closed));
        assert_eq!((interval.wraps(), interval.is_full_loop()), (wraps, full));
        assert_eq!(set.locate(k.position()).unwrap().is_some(), closed);
    }
}

use cosmos_api::{
    ArcClearanceParameter, CancellationState, ClearanceParameter, DirectedFragment,
    ErrorCode, ErrorStage, RouteParameter, RoutePosition,
};

fn along(piece: u32, n: u32, d: u32) -> RoutePosition {
    RoutePosition { piece, parameter: RouteParameter::Line(ClearanceParameter::from_ratio(n, d).unwrap()) }
}

fn around(piece: u32, chart: u8, n: u64, d: u64) -> RoutePosition {
    let t = ArcClearanceParameter::from_chart_ratio(chart, n, d).unwrap();
    RoutePosition { piece, parameter: RouteParameter::Circular(t) }
}

#[test]
fn a_seam_accepts_both_parameters_and_checks_the_short_arc_even_for_empty_sets() {
    let arc = DirectedFragment::Arc {
        start: [5, 0], end: [3, 4], center: [0, 0], direction: Counterclockwise,
    };
    let path = [RoutePiece::Arc(arc), RoutePiece::Line([p(3, 4), p(5, 0)])];
    let profile = route_clearance_profile(&path, Loop, target(0, 3, 4)).unwrap();
    let inside = profile.feasible(ClearanceCondition::StrictlyLess).unwrap();
    let end = around(0, 0, 2, 4);
    let start = along(1, 0, 7);
    for pos in [end, start] {
        let hit = inside.locate(pos).unwrap().unwrap();
        assert_eq!(hit.position().piece, pos.piece);
        assert!(hit.is_event());
        assert_eq!(hit.knot().position().piece, 1);
        assert_eq!(hit.knot().incoming().unwrap().piece, 0);
        assert_eq!(hit.point().compare_nm([3, 4]).unwrap(), [Equal, Equal]);
    }
    assert_eq!(profile.locate(end).unwrap().group_index(), profile.locate(start).unwrap().group_index());
    let cross = around(0, 0, 2, 6);
    let hit = profile.locate(cross).unwrap();
    let RouteParameter::Circular(t) = hit.position().parameter else { panic!("查询应保留原圆弧参数") };
    assert_eq!(t.parts().b, 6);
    assert_eq!(hit.relation(), Equal);
    assert_eq!(hit.point().compare_nm([4, 3]).unwrap(), [Equal, Equal]);
    assert!(inside.locate(cross).unwrap().is_none());
    let never = route_clearance_profile(&path, Loop, target(0, 0, 12)).unwrap();
    let empty = never.feasible(ClearanceCondition::AtLeast).unwrap();
    assert!(empty.is_empty());
    assert!(empty.locate(start).unwrap().is_none());
    for pos in [around(0, 0, 3, 5), around(0, 1, 1, 2), along(0, 0, 1), around(1, 0, 0, 1), along(2, 0, 1)] {
        for error in [profile.locate(pos).err().unwrap(), empty.locate(pos).err().unwrap()] {
            assert_eq!(error.code, ErrorCode::ContractMismatch);
            assert_eq!(error.stage, Some(ErrorStage::InputValidation));
            assert_eq!(error.input_index, Some(u64::from(pos.piece)));
        }
    }
}

#[test]
fn both_periodic_and_independent_ends_have_an_open_interval_before_return() {
    let path = [lap()];
    for domain in [Loop, Travel] {
        let profile = route_clearance_profile(&path, domain, target(5, 0, 0)).unwrap();
        let start = profile.locate(around(0, 0, 0, 1)).unwrap();
        let near = profile.locate(around(0, 3, 1, 2)).unwrap();
        let end = profile.locate(around(0, 3, 1, 1)).unwrap();
        assert!(start.is_event() && end.is_event() && !near.is_event());
        assert_eq!(near.group_index(), 0);
        assert_eq!(near.relation(), Greater);
        assert_eq!(near.point().compare_nm([4, -3]).unwrap(), [Equal, Equal]);
        assert_eq!(end.group_index(), usize::from(domain == Travel));
        let set = profile.feasible(ClearanceCondition::Equal).unwrap();
        assert_eq!(set.len(), if domain == Travel { 2 } else { 1 });
        assert!(set.locate(around(0, 3, 1, 2)).unwrap().is_none());
        assert!(set.locate(around(0, 3, 1, 1)).unwrap().is_some());
    }
}

#[test]
fn all_six_conditions_match_exact_samples_on_both_passes_and_merge_only_across_a_true_seam() {
    use ClearanceCondition::*;
    let a = p(-2, 0);
    let b = p(2, 0);
    let path = [RoutePiece::Line([a, b]), RoutePiece::Line([b, a])];
    for domain in [Travel, Loop] {
        let profile = route_clearance_profile(&path, domain, target(0, 0, 1)).unwrap();
        for (condition, linear, periodic) in [
            (StrictlyLess, 2, 2), (AtMost, 2, 2), (Equal, 4, 4),
            (NotEqual, 5, 4), (AtLeast, 3, 2), (StrictlyGreater, 3, 2),
        ] {
            let set = profile.feasible(condition).unwrap();
            assert_eq!(set.len(), if domain == Travel { linear } else { periodic });
            assert!(set.get(set.len()).is_none());
            assert_eq!(set.iter().filter(|v| v.wraps()).count(), usize::from(domain == Loop && periodic < linear));
            for piece in 0..=1 {
                for n in 0..=8 {
                    let pos = along(piece, n, 8);
                    let d = (n as i32 - 4).abs();
                    let allowed = match condition {
                        StrictlyLess => d < 2, AtMost => d <= 2, Equal => d == 2,
                        NotEqual => d != 2, AtLeast => d >= 2, StrictlyGreater => d > 2,
                    };
                    let hit = profile.locate(pos).unwrap();
                    assert_eq!(hit.relation(), d.cmp(&2));
                    assert_eq!(hit.is_event(), n % 2 == 0 && n != 4);
                    assert_eq!(set.locate(pos).unwrap().is_some(), allowed);
                }
            }
        }
        let set = profile.feasible(AtLeast).unwrap();
        if domain == Loop {
            let first = set.get(0).unwrap();
            assert!(first.wraps() && !first.is_full_loop());
            assert!(first.includes_start() && first.includes_end());
            assert_eq!((first.start().position().piece, first.end().position().piece), (1, 0));
            for (k, n) in [(first.start(), 3), (first.end(), 1)] {
                let RouteParameter::Line(t) = k.position().parameter else { panic!("缺少直段参数") };
                assert_eq!(t.compare_ratio(n, 4).unwrap(), core::cmp::Ordering::Equal);
            }
            let middle = set.get(1).unwrap();
            assert!(!middle.wraps());
            assert_eq!((middle.start().position().piece, middle.end().position().piece), (0, 1));
        }
    }
}

#[test]
fn an_excluded_seam_does_not_join_two_components_and_an_interior_stop_is_an_interval() {
    let [a, b, c] = [p(0, 0), p(2, 0), p(-2, 0)];
    let path = [RoutePiece::Line([a, b]), RoutePiece::Line([b, c]), RoutePiece::Line([c, a])];
    let profile = route_clearance_profile(&path, Loop, target(0, 0, 0)).unwrap();
    let set = profile.feasible(ClearanceCondition::NotEqual).unwrap();
    assert_eq!(set.len(), 2);
    for (i, interval) in set.iter().enumerate() {
        assert!(!interval.includes_start() && !interval.includes_end());
        assert_eq!(interval.wraps(), i == 1);
    }
    assert!(set.locate(along(2, 1, 1)).unwrap().is_none());
    let path = [RoutePiece::Line([a, b]), RoutePiece::Line([b, b]), RoutePiece::Line([b, a])];
    let stationary = route_clearance_profile(&path, Loop, target(2, 0, 0)).unwrap();
    let set = stationary.feasible(ClearanceCondition::Equal).unwrap();
    let interval = set.get(0).unwrap();
    assert_eq!((interval.start().position().piece, interval.end().position().piece), (1, 2));
    assert!(interval.includes_start() && interval.includes_end());
    let inside = set.locate(along(1, 1, 2)).unwrap().unwrap();
    assert!(!inside.is_event());
    assert_eq!(inside.point().compare_nm([2, 0]).unwrap(), [Equal, Equal]);
}

#[test]
fn all_three_entries_observe_cancellation() {
    let path = [lap()];
    let profile = route_clearance_profile(&path, Loop, target(0, 0, 0)).unwrap();
    let set = profile.feasible(ClearanceCondition::Equal).unwrap();
    let pos = around(0, 1, 1, 3);
    let state = CancellationState::new();
    state.request_cancel();
    for error in [
        profile.locate_with_cancel(pos, state.token()).err().unwrap(),
        profile.feasible_with_cancel(ClearanceCondition::Equal, state.token()).err().unwrap(),
        set.locate_with_cancel(pos, state.token()).err().unwrap(),
    ] {
        assert_eq!(error.code, ErrorCode::Cancelled);
    }
}
