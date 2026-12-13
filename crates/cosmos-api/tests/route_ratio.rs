use core::cmp::Ordering::{Equal, Greater};
use cosmos_api::{
    ArcDirection::Counterclockwise, ClearanceCondition::StrictlyGreater, ClearanceObstacle,
    ClearanceSupport, DirectedFragment, Point, RawPoint32, RouteDomain::Travel, RouteParameter,
    RoutePiece::{Arc, Line}, route_margin_profile,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn target(x: i32, y: i32, threshold_nm: u32) -> ClearanceObstacle {
    ClearanceObstacle { support: ClearanceSupport::Point(p(x, y)), threshold_nm }
}

fn short() -> DirectedFragment {
    DirectedFragment::Arc { start: [5, 0], end: [3, 4], center: [0, 0], direction: Counterclockwise }
}

#[test]
fn crossing_a_short_arc_selects_the_next_origin_not_an_extended_chart() {
    let path = [Arc(short()), Line([p(3, 4), p(3, 9)])];
    let targets = [target(5, 0, 0), target(3, 9, 0)];
    let map = route_margin_profile(&path, Travel, &targets).unwrap();
    let safe = map.feasible(StrictlyGreater).unwrap();
    let result = safe.simplest_ratio(0, 1);
    assert!(matches!(result, Ok(Some(_))), "应选择短弧后第一处可取的整数参数");
    let selected = result.unwrap().unwrap();
    assert_eq!(selected.relation(), Greater);
    assert_eq!(selected.position().piece, 1);
    let RouteParameter::Line(t) = selected.position().parameter else { panic!("应选直段出发参数") };
    assert_eq!(t.compare_ratio(0, 1).unwrap(), Equal);
    assert_eq!(selected.knot().incoming().unwrap().piece, 0);
    assert_eq!(selected.point().compare_nm([3, 4]).unwrap(), [Equal; 2]);
    assert_eq!(selected.states().unwrap().counts().greater(), 2);
}

use cosmos_api::{
    CancellationState, CircleTraversal, ClearanceCondition as Rule, ErrorCode, ErrorStage,
    RouteDomain::Loop, RoutePiece::Circle, route_clearance_profile, segment_obstacle_map,
};

fn lap() -> CircleTraversal {
    CircleTraversal { start: p(5, 0), center: p(0, 0), direction: Counterclockwise }
}

fn check_chart(t: RouteParameter, chart: u8, n: u64, d: u64) {
    let RouteParameter::Circular(x) = t else { panic!("应返回图内参数") };
    assert_eq!(x.chart_index(), chart);
    assert_eq!(x.compare_ratio(n, d).unwrap(), Equal);
}

#[test]
fn an_excluded_join_uses_the_incoming_short_tail_and_never_takes_the_next_zero() {
    let path = [Arc(short()), Line([p(3, 4), p(3, 9)])];
    let targets = [target(5, 0, 0), target(3, 4, 0)];
    let map = route_margin_profile(&path, Travel, &targets).unwrap();
    let set = map.feasible(StrictlyGreater).unwrap();
    assert_eq!(set.len(), 2);
    // 短弧实际图为 (0,1/2)，两个端点均被排除。
    assert!(set.simplest_ratio(0, 2).unwrap().is_none());
    let sample = set.simplest_ratio(0, 3).unwrap().unwrap();
    check_chart(sample.position().parameter, 0, 1, 3);
    assert_eq!(sample.point().compare_nm([4, 3]).unwrap(), [Equal; 2]);
    let other = set.simplest_ratio(1, 1).unwrap().unwrap();
    assert_eq!(other.position().piece, 1);
    assert_eq!(other.point().compare_nm([3, 9]).unwrap(), [Equal; 2]);

    let alone = route_clearance_profile(&path[..1], Travel, targets[1]).unwrap();
    let terminal = alone.feasible(Rule::Equal).unwrap();
    assert!(terminal.simplest_ratio(0, 1).unwrap().is_none());
    check_chart(terminal.simplest_ratio(0, 2).unwrap().unwrap().position().parameter, 0, 1, 2);
}

#[test]
fn an_earlier_quarter_turn_beats_the_next_piece_origin() {
    let path = [Arc(DirectedFragment::Arc {
        start: [5, 0], end: [0, -5], center: [0, 0], direction: Counterclockwise,
    }), Line([p(0, -5), p(1, -5)])];
    let profile = route_clearance_profile(&path, Travel, target(5, 0, 0)).unwrap();
    let set = profile.feasible(StrictlyGreater).unwrap();
    let sample = set.simplest_ratio(0, 1).unwrap().unwrap();
    assert_eq!(sample.position().piece, 0);
    check_chart(sample.position().parameter, 0, 1, 1);
    assert_eq!(sample.point().compare_nm([0, 5]).unwrap(), [Equal; 2]);
}

#[test]
fn full_period_seam_hole_and_wrapping_components_use_original_order() {
    let path = [Circle(lap())];
    let point = route_clearance_profile(&path, Loop, target(5, 0, 0)).unwrap();
    for (rule, n) in [(Rule::AtLeast, 0), (Rule::Equal, 0), (Rule::NotEqual, 1)] {
        let set = point.feasible(rule).unwrap();
        let sample = set.simplest_ratio(0, 1).unwrap().unwrap();
        check_chart(sample.position().parameter, 0, n, 1);
    }
    let batch = [target(5, 0, 2), target(-5, 0, 2)];
    let margin = route_margin_profile(&path, Loop, &batch).unwrap();
    let set = margin.feasible(Rule::AtMost).unwrap();
    assert_eq!(set.len(), 2);
    assert!(set.get(0).unwrap().wraps());
    check_chart(set.simplest_ratio(0, 1).unwrap().unwrap().position().parameter, 0, 0, 1);
    check_chart(set.simplest_ratio(1, 1).unwrap().unwrap().position().parameter, 1, 1, 1);
}

#[test]
fn missing_rational_witnesses_are_different_from_empty_or_invalid_queries() {
    let path = [Line([p(0, 0), p(10, 0)])];
    let map = route_clearance_profile(&path, Travel, target(5, 1, 2)).unwrap();
    let exact = map.feasible(Rule::Equal).unwrap();
    assert_eq!(exact.len(), 2);
    for i in 0..2 {
        let irrational = exact.get(i).unwrap().start().position();
        assert!(exact.locate(irrational).unwrap().is_some());
        assert!(exact.simplest_ratio(i, u32::MAX).unwrap().is_none());
    }
    for (i, bound, index) in [(0, 0, None), (2, 2, Some(2)), (usize::MAX, 1, Some(usize::MAX as u64))] {
        let e = exact.simplest_ratio(i, bound).err().unwrap();
        assert_eq!((e.code, e.stage, e.input_index),
            (ErrorCode::ContractMismatch, Some(ErrorStage::InputValidation), index));
    }
    let state = CancellationState::new();
    state.request_cancel();
    let e = exact.simplest_ratio_with_cancel(0, 2, state.token()).err().unwrap();
    assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}

#[test]
fn first_fraction_on_each_visit_matches_small_exhaustion_and_single_piece_sampling() {
    let a = p(0, 0);
    let b = p(12, 0);
    let path = [Line([a, b]), Line([b, a])];
    // 只允许 4<x<6，各次经过的局部区间分别为 (1/3,1/2)、(1/2,2/3)。
    let targets = [target(0, 0, 4), target(12, 0, 6)];
    let margin = route_margin_profile(&path, Loop, &targets).unwrap();
    let set = margin.feasible(StrictlyGreater).unwrap();
    assert_eq!(set.len(), 2);
    for (i, endpoints) in [[a, b], [b, a]].into_iter().enumerate() {
        let map = segment_obstacle_map(endpoints, &targets).unwrap();
        let single = map.feasible_by_group(&[0, 0], &[StrictlyGreater]).unwrap();
        let original = single.get(0).unwrap();
        for bound in [1, 4, 5, 8] {
            let mut candidates = (1..=bound).flat_map(|d| (0..=d).map(move |n| (n, d)));
            let brute = candidates.find(|&(n, d)| {
                let x = 12 * if i == 0 { n } else { d - n };
                4*d < x && x < 6*d
            });
            let direct = original.simplest_ratio(bound).unwrap();
            let sample = set.simplest_ratio(i, bound).unwrap();
            assert_eq!(sample.is_some(), brute.is_some());
            assert_eq!(sample.is_some(), direct.is_some());
            if let Some(hit) = sample {
                let (n, d) = brute.unwrap();
                assert_eq!(hit.position().piece as usize, i);
                let RouteParameter::Line(t) = hit.position().parameter else { panic!("应选直段") };
                let f = t.parts();
                assert_eq!((f.offset, f.denominator), (i128::from(n), i128::from(d)));
                assert_eq!(t.compare(direct.unwrap()).unwrap(), Equal);
                assert_eq!(hit.states().unwrap().counts().greater(), 2);
            }
        }
    }
}
