use core::cmp::Ordering::Equal;
use cosmos_api::{
    ClearanceCondition::AtLeast, ClearanceObstacle, ClearanceSupport, Point, RawPoint32,
    RouteDomain::Travel, RouteParameter, RoutePiece::Line, route_clearance_profile,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn obstacle(q: Point) -> ClearanceObstacle {
    ClearanceObstacle { support: ClearanceSupport::Point(q), threshold_nm: 0 }
}

#[test]
fn an_interior_projection_is_not_its_entire_feasible_cell() {
    let path = [Line([p(0, 1), p(9, 1)])];
    let q = p(3, 0);
    let map = route_clearance_profile(&path, Travel, obstacle(q)).unwrap();
    let set = map.feasible(AtLeast).unwrap();
    let nearest = set.nearest_to(q).unwrap().unwrap();
    let sample = nearest.simplest_ratio(0, 3);
    assert!(matches!(sample, Ok(Some(_))), "最优投影应能以 1/3 的直段参数精确取得");
    assert!(nearest.simplest_ratio(0, 2).unwrap().is_none());
    let sample = sample.unwrap().unwrap();
    let RouteParameter::Line(t) = sample.position().parameter else { panic!("直段") };
    assert_eq!((t.parts().offset, t.parts().denominator), (1, 3));
    assert_eq!(sample.point().compare_nm([3, 1]).unwrap(), [Equal; 2]);
}

use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, CircleTraversal, ClearanceCondition::{StrictlyGreater, StrictlyLess},
    ClearanceRule, DirectedFragment, ErrorCode, ErrorStage, RouteDomain::Loop, RoutePiece::{Arc, Circle},
    route_margin_profile,
};

fn arc() -> DirectedFragment {
    DirectedFragment::Arc { center: [0, 0], start: [5, 0], end: [3, 4], direction: Counterclockwise }
}

fn lap() -> CircleTraversal {
    CircleTraversal { center: p(0, 0), start: p(5, 0), direction: Counterclockwise }
}

#[test]
fn sample_a_real_optimum_on_an_open_constant_arc_and_check_each_target() {
    let path = [Arc(arc())];
    let targets = [obstacle(p(5, 0)), obstacle(p(3, 4)), ClearanceObstacle {
        support: ClearanceSupport::Point(p(0, 0)), threshold_nm: 5,
    }];
    let map = route_margin_profile(&path, Travel, &targets).unwrap();
    let rules = [ClearanceRule::StrictlyGreater, ClearanceRule::StrictlyGreater, ClearanceRule::AtLeast];
    let safe = map.feasible_by_target(&rules).unwrap();
    let best = safe.nearest_to(p(0, 0)).unwrap().unwrap();
    assert!(best.attained() && !best.pair_attained());
    assert!(best.simplest_ratio(0, 2).unwrap().is_none());
    let sample = best.simplest_ratio(0, 3).unwrap().unwrap();
    assert_eq!(sample.point().compare_nm([4, 3]).unwrap(), [Equal; 2]);
    assert_eq!(sample.states().unwrap().counts().equal(), 1);
    assert!(best.locate(sample.position()).unwrap().is_some());
    let RouteParameter::Circular(t) = sample.position().parameter else { panic!("弧") };
    assert_eq!(t.compare_ratio(1, 3).unwrap(), Equal);
}

#[test]
fn irrational_radial_time_is_not_replaced_by_a_neighboring_fraction() {
    let path = [Circle(lap())];
    let map = route_clearance_profile(&path, Loop, obstacle(p(0, 0))).unwrap();
    let set = map.feasible(AtLeast).unwrap();
    let best = set.nearest_to(p(1, 1)).unwrap().unwrap();
    assert!(best.attained() && best.get(0).unwrap().is_singleton());
    // 半角参数 √2−1，任何有理位置都不会达到同一距离。
    assert!(best.simplest_ratio(0, u32::MAX).unwrap().is_none());
    let radial = set.nearest_to(p(4, 3)).unwrap().unwrap();
    assert!(radial.simplest_ratio(0, 2).unwrap().is_none());
    assert_eq!(radial.simplest_ratio(0, 3).unwrap().unwrap().point().compare_nm([4, 3]).unwrap(), [Equal; 2]);
}

#[test]
fn the_same_coordinate_retains_each_pass_and_the_departing_identity() {
    let path = [Circle(lap()), Arc(arc()), Line([p(3, 4), p(5, 0)])];
    let map = route_clearance_profile(&path, Travel, obstacle(p(0, 0))).unwrap();
    let set = map.feasible(AtLeast).unwrap();
    let best = set.nearest_to(p(5, 0)).unwrap().unwrap();
    assert_eq!(best.len(), 3);
    for index in 0..3 {
        let sample = best.simplest_ratio(index, 1).unwrap().unwrap();
        assert_eq!(sample.position().piece as usize, index);
        assert_eq!(sample.point().compare_nm([5, 0]).unwrap(), [Equal; 2]);
        assert_eq!(sample.knot().incoming().is_some(), index == 1);
    }
    let join = set.nearest_to(p(3, 4)).unwrap().unwrap();
    assert_eq!(join.len(), 2);
    assert!(join.simplest_ratio(0, 1).unwrap().is_none());
    let sample = join.simplest_ratio(1, 1).unwrap().unwrap();
    assert_eq!(sample.position().piece, 2);
    assert_eq!(sample.knot().incoming().unwrap().piece, 1);
}

#[test]
fn a_wrapped_interval_starts_at_the_periodic_cut_for_sampling() {
    let path = [Circle(lap())];
    let target = ClearanceObstacle { support: ClearanceSupport::Point(p(5, 0)), threshold_nm: 6 };
    let map = route_clearance_profile(&path, Loop, target).unwrap();
    for condition in [StrictlyLess, cosmos_api::ClearanceCondition::AtMost] {
        let set = map.feasible(condition).unwrap();
        let best = set.nearest_to(p(0, 0)).unwrap().unwrap();
        let v = best.get(0).unwrap();
        assert!(v.wraps() && !v.is_full_loop());
        let sample = best.simplest_ratio(0, 1).unwrap().unwrap();
        assert!(sample.is_event() && sample.group_index() == 0);
        let RouteParameter::Circular(t) = sample.position().parameter else { panic!("整圆") };
        assert_eq!((t.chart_index(), t.compare_ratio(0, 1).unwrap()), (0, Equal));
    }
}

#[test]
fn a_missing_component_invalid_limit_and_cancellation_have_distinct_errors() {
    let path = [Circle(lap())];
    let map = route_clearance_profile(&path, Loop, obstacle(p(5, 0))).unwrap();
    let set = map.feasible(StrictlyGreater).unwrap();
    let limit = set.nearest_to(p(5, 0)).unwrap().unwrap();
    assert!(!limit.attained());
    let error = limit.simplest_ratio(0, 1).err().unwrap();
    assert_eq!((error.code, error.input_index), (ErrorCode::ContractMismatch, Some(0)));
    let all = set.nearest_to(p(0, 0)).unwrap().unwrap();
    let error = all.simplest_ratio(0, 0).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::ContractMismatch, Some(ErrorStage::InputValidation)));
    let state = CancellationState::new();
    state.request_cancel();
    let error = all.simplest_ratio_with_cancel(0, 1, state.token()).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    let sample = all.simplest_ratio(0, 1).unwrap().unwrap();
    assert_eq!(sample.point().compare_nm([0, 5]).unwrap(), [Equal; 2]);
}
