use core::cmp::Ordering::{Equal, Greater};
use cosmos_api::{
    ArcDirection::Counterclockwise, ClearanceObstacle, ClearanceRule::{AtLeast, StrictlyGreater},
    ClearanceSupport, DirectedFragment, Point, RawPoint32, RouteDomain::Travel,
    RoutePiece::Line, route_margin_profile,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn example() -> [ClearanceObstacle; 2] {
    let arc = DirectedFragment::Arc {
        center: [0, 0], start: [1, -1], end: [1, 1], direction: Counterclockwise,
    };
    let line = DirectedFragment::Segment { start: [0, 2], end: [4, 2] };
    [arc, line].map(|f| ClearanceObstacle { support: ClearanceSupport::Fragment(f), threshold_nm: 1 })
}

#[test]
fn the_same_minimum_margin_can_describe_a_forbidden_limit_and_a_legal_interval() {
    let path = [Line([p(1, 1), p(2, 1)]), Line([p(2, 1), p(4, 1)])];
    let targets = example();
    let map = route_margin_profile(&path, Travel, &targets).unwrap();
    let rules = [StrictlyGreater, AtLeast];
    let set = map.feasible_by_target(&rules);
    assert!(set.is_ok(), "短弧严格大于、直段允许等号时应有可行开段");
    let set = set.unwrap();
    assert_eq!(set.len(), 1);
    let run = set.get(0).unwrap();
    assert!(!run.includes_start() && run.includes_end());
    assert_eq!((run.start().at(), run.start().after()), (Equal, Some(Equal)));
    let q = p(1, 1);
    let best = set.nearest_to(q).unwrap().unwrap();
    assert!(!best.attained());
    assert_eq!(best.infimum_visit().point().compare_nm([2, 1]).unwrap(), [Greater, Equal]);
}

use cosmos_api::{
    ArcClearanceParameter, CancellationState, CircleTraversal, ClearanceCondition, ClearanceParameter,
    ErrorCode, ErrorStage, RouteDomain::Loop, RouteParameter, RoutePiece::{Arc, Circle},
    RoutePosition, segment_obstacle_map,
};

fn point(q: Point, threshold_nm: u32) -> ClearanceObstacle {
    ClearanceObstacle { support: ClearanceSupport::Point(q), threshold_nm }
}

#[test]
fn uniform_rules_match_the_original_profile_and_the_last_duplicate_matters() {
    let path = [Line([p(1, 1), p(4, 1)])];
    let targets = example();
    let map = route_margin_profile(&path, Travel, &targets).unwrap();
    for (rule, condition, count) in [
        (AtLeast, ClearanceCondition::AtLeast, 1),
        (StrictlyGreater, ClearanceCondition::StrictlyGreater, 0),
    ] {
        let rules = [rule; 2];
        let same = map.feasible_by_target(&rules).unwrap();
        let condition_set = map.feasible(condition).unwrap();
        assert_eq!(same.len(), count);
        assert_eq!(same.len(), condition_set.len());
        assert_eq!(condition_set.condition(), condition);
        if count == 1 {
            let interval = same.get(0).unwrap();
            assert!(interval.includes_start() && interval.includes_end());
            for k in [interval.start(), interval.end()] {
                assert!(condition_set.locate(k.position()).unwrap().is_some());
            }
            let nearest = same.nearest_to(p(1, 1)).unwrap().unwrap();
            assert!(nearest.attained());
            assert_eq!(nearest.infimum_visit().point().compare_nm([2, 1]).unwrap(), [Greater, Equal]);
        }
    }
    let [a, b] = targets;
    let repeated = [a, a, b];
    let map = route_margin_profile(&path, Travel, &repeated).unwrap();
    assert!(map.feasible_by_target(&[AtLeast, AtLeast, StrictlyGreater]).unwrap().is_empty());
}

#[test]
fn one_piece_agrees_with_the_single_segment_solver_including_the_exact_cut() {
    let path = [p(0, 1), p(4, 1)];
    let pieces = [Line(path)];
    let targets = example();
    let map = route_margin_profile(&pieces, Travel, &targets).unwrap();
    let single = segment_obstacle_map(path, &targets).unwrap();
    let rules = [StrictlyGreater, AtLeast];
    let set = map.feasible_by_target(&rules).unwrap();
    let one = single.feasible(&rules).unwrap();
    assert!(core::ptr::eq(set.rules(), &rules[..]));
    assert_eq!((set.len(), one.len()), (1, 1));
    let run = set.get(0).unwrap();
    let RouteParameter::Line(cut) = run.start().position().parameter else { panic!("直段") };
    assert_ne!(cut.parts().coefficient, 0);
    assert_eq!(cut.compare(one.get(0).unwrap().lower()).unwrap(), Equal);
    assert!(set.locate(run.start().position()).unwrap().is_none());
    let states = map.locate(run.start().position()).unwrap().states().unwrap();
    assert_eq!(states.counts().equal(), 2);
    for i in 0..=4 {
        let t = ClearanceParameter::from_ratio(i, 4).unwrap();
        let pos = RoutePosition { piece: 0, parameter: RouteParameter::Line(t) };
        assert_eq!(set.locate(pos).unwrap().is_some(), one.locate(t).unwrap().is_some());
        assert_eq!(set.locate(pos).unwrap().is_some(), i >= 3);
    }
    let sample = set.simplest_ratio(0, 1).unwrap().unwrap();
    assert_eq!(sample.point().compare_nm([4, 1]).unwrap(), [Equal; 2]);
    assert_eq!(sample.states().unwrap().counts().equal(), 1);
}

#[test]
fn a_periodic_cut_depends_on_which_equality_is_strict() {
    let o = p(0, 0);
    let a = p(5, 0);
    let path = [Circle(CircleTraversal { center: o, start: a, direction: Counterclockwise })];
    let targets = [point(o, 5), point(a, 0), point(p(100, 100), 1)];
    let map = route_margin_profile(&path, Loop, &targets).unwrap();
    let rules = [AtLeast, StrictlyGreater, AtLeast];
    let set = map.feasible_by_target(&rules).unwrap();
    assert_eq!(set.len(), 1);
    let v = set.get(0).unwrap();
    assert!(v.wraps() && !v.is_full_loop() && !v.includes_start() && !v.includes_end());
    let seam = map.get(0).unwrap();
    for pos in [seam.position(), seam.incoming().unwrap()] {
        assert!(set.locate(pos).unwrap().is_none());
        assert_eq!(map.locate(pos).unwrap().relation(), Equal);
    }
    let sample = set.simplest_ratio(0, 1).unwrap().unwrap();
    assert_eq!(sample.relation(), Equal);
    assert_eq!(sample.states().unwrap().get(1).unwrap().0, Greater);
    let all = set.nearest_to(o).unwrap().unwrap();
    assert!(all.attained() && !all.pair_attained());
    assert!(all.locate(sample.position()).unwrap().is_some());
    assert!(!set.nearest_to(a).unwrap().unwrap().attained());
    let other = [StrictlyGreater, AtLeast, AtLeast];
    assert!(map.feasible_by_target(&other).unwrap().is_empty());
    let far = [AtLeast, AtLeast, StrictlyGreater];
    assert!(map.feasible_by_target(&far).unwrap().get(0).unwrap().is_full_loop());
}

#[test]
fn strict_join_excludes_both_identities_and_a_masked_event_stays_forbidden() {
    let path = [
        Arc(DirectedFragment::Arc { center: [0, 0], start: [5, 0], end: [3, 4], direction: Counterclockwise }),
        Line([p(3, 4), p(3, 10)]),
    ];
    let targets = [point(p(3, 4), 0), point(p(3, 8), 1), point(p(3, 8), 0)];
    let map = route_margin_profile(&path, Travel, &targets).unwrap();
    let rules = [StrictlyGreater, AtLeast, StrictlyGreater];
    let set = map.feasible_by_target(&rules).unwrap();
    assert_eq!(set.len(), 3);
    let v = set.get(0).unwrap();
    assert!(v.includes_start() && !v.includes_end() && !set.get(1).unwrap().includes_start());
    for pos in [v.end().incoming().unwrap(), v.end().position()] {
        assert!(set.locate(pos).unwrap().is_none());
    }
    let hidden = RoutePosition { piece: 1, parameter: RouteParameter::Line(
        ClearanceParameter::from_ratio(2, 3).unwrap(),
    ) };
    assert!(set.locate(hidden).unwrap().is_none());
    assert_eq!(map.locate(hidden).unwrap().states().unwrap().get(2).unwrap().0, Equal);
    let best = set.nearest_to(p(3, 8)).unwrap().unwrap();
    assert_eq!(best.len(), 2);
    assert!(best.pair_attained());
    for component in best.iter() {
        let state = best.locate(component.start().position()).unwrap().unwrap().states().unwrap();
        assert_eq!(state.get(1).unwrap().0, Equal);
    }
    let arc = RoutePosition { piece: 0, parameter: RouteParameter::Circular(
        ArcClearanceParameter::from_chart_ratio(0, 1, 3).unwrap(),
    ) };
    assert!(set.locate(arc).unwrap().is_some());
}

#[test]
fn invalid_lengths_and_cancellation_are_not_empty_domains() {
    let path = [Line([p(1, 1), p(4, 1)])];
    let targets = example();
    let map = route_margin_profile(&path, Travel, &targets).unwrap();
    for invalid in [&[][..], &[AtLeast], &[AtLeast; 3]] {
        let e = map.feasible_by_target(invalid).err().unwrap();
        assert_eq!((e.code, e.stage), (ErrorCode::ContractMismatch, Some(ErrorStage::InputValidation)));
    }
    let state = CancellationState::new();
    state.request_cancel();
    let rules = [StrictlyGreater, AtLeast];
    let e = map.feasible_by_target_with_cancel(&rules, state.token()).err().unwrap();
    assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    assert!(!map.feasible_by_target(&rules).unwrap().is_empty());
}
