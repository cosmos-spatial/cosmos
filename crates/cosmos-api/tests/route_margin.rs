use core::cmp::Ordering::{Equal, Less};
use cosmos_api::{
    ClearanceCondition::AtLeast, ClearanceObstacle, ClearanceSupport, Point, RawPoint32,
    RouteDomain::Travel, RouteParameter, RoutePiece::Line, route_margin_profile,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn target(x: i32, threshold_nm: u32) -> ClearanceObstacle {
    ClearanceObstacle { support: ClearanceSupport::Point(p(x, 0)), threshold_nm }
}

#[test]
fn simultaneous_exits_and_entries_can_leave_only_one_instant() {
    let path = [Line([p(0, 0), p(10, 0)])];
    let targets = [target(2, 3), target(9, 4)];
    let profile = route_margin_profile(&path, Travel, &targets);
    assert!(profile.is_ok(), "应保留两个净距下限共同允许的孤点");
    let profile = profile.unwrap();
    assert_eq!(profile.iter().map(|k| (k.at(), k.after())).collect::<Vec<_>>(),
        [(Less, Some(Less)), (Equal, Some(Less)), (Less, None)]);
    let solution = profile.feasible(AtLeast).unwrap();
    assert_eq!(solution.len(), 1);
    let run = solution.get(0).unwrap();
    assert!(run.includes_start() && run.includes_end());
    for k in [run.start(), run.end()] {
        let RouteParameter::Line(t) = k.position().parameter else { panic!("应为直段参数") };
        assert_eq!(t.compare_ratio(1, 2).unwrap(), Equal);
    }
}

use core::cmp::Ordering::Greater;
use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, CircleTraversal, ClearanceCondition as Rule,
    ClearanceParameter, DirectedFragment, ErrorCode, ErrorStage, RouteDomain::Loop, RouteKnot,
    RoutePiece::{Arc, Circle}, RoutePosition, arc_obstacle_map, circle_obstacle_map,
    route_clearance_profile, route_margin_profile_with_cancel, segment_obstacle_map,
};

fn line(i: u32, n: u32, d: u32) -> RoutePosition {
    RoutePosition { piece: i, parameter: RouteParameter::Line(ClearanceParameter::from_ratio(n, d).unwrap()) }
}

fn formula(k: RouteKnot) -> [i128; 6] {
    let RouteParameter::Line(t) = k.position().parameter else { panic!("要求直段参数") };
    let a = t.parts();
    [a.offset, i128::from(a.branch), a.constant, a.coefficient, a.radicand, a.denominator]
}

fn arc() -> DirectedFragment {
    DirectedFragment::Arc { start: [5, 0], end: [3, 4], center: [0, 0], direction: Counterclockwise }
}

fn circle() -> CircleTraversal {
    CircleTraversal { start: p(5, 0), center: p(0, 0), direction: Counterclockwise }
}

#[test]
fn first_formula_wins_a_tie_and_a_hidden_event_remains_in_the_table() {
    let path = [Line([p(0, 0), p(10, 0)])];
    let [a, b] = [target(2, 3), target(9, 4)];
    let pick = |t| formula(route_clearance_profile(&path, Travel, t).unwrap().get(1).unwrap());
    assert_ne!(pick(a), pick(b));
    for targets in [[a, b], [b, a]] {
        let group = route_margin_profile(&path, Travel, &targets).unwrap();
        assert_eq!(formula(group.get(1).unwrap()), pick(targets[0]));
        assert!(group.feasible(AtLeast).unwrap().locate(line(0, 1, 2)).unwrap().is_some());
    }
    let blockers = [b, a, target(5, 1)];
    let masked = route_margin_profile(&path, Travel, &blockers).unwrap();
    assert!(masked.feasible(AtLeast).unwrap().is_empty());
    let middle = masked.locate(line(0, 5, 10)).unwrap();
    assert!(middle.is_event());
    assert_eq!(middle.relation(), Less);
    assert_eq!(formula(middle.knot()), pick(b));
}

#[test]
fn all_rules_match_a_single_group_on_the_exact_line_map() {
    let path = [p(0, 0), p(8, 0)];
    let pieces = [Line(path)];
    let targets = [
        ClearanceObstacle { support: ClearanceSupport::Fragment(
            DirectedFragment::Segment { start: [2, 1], end: [6, 1] }), threshold_nm: 1 },
        ClearanceObstacle { support: ClearanceSupport::Fragment(
            DirectedFragment::Segment { start: [4, -1], end: [4, 1] }), threshold_nm: 1 },
        target(4, 0),
    ];
    let single = segment_obstacle_map(path, &targets).unwrap();
    let route = route_margin_profile(&pieces, Travel, &targets).unwrap();
    for rule in [Rule::StrictlyLess, Rule::AtMost, Rule::Equal, Rule::NotEqual, AtLeast, Rule::StrictlyGreater] {
        let expected = single.feasible_by_group(&[0; 3], &[rule]).unwrap();
        let actual = route.feasible(rule).unwrap();
        assert_eq!(actual.len(), expected.len());
        for (i, run) in actual.iter().enumerate() {
            let old = expected.get(i).unwrap();
            assert!(!run.wraps() && !run.is_full_loop());
            assert_eq!((run.includes_start(), run.includes_end()), (old.includes_lower(), old.includes_upper()));
            for (k, t) in [(run.start(), old.lower()), (run.end(), old.upper())] {
                let RouteParameter::Line(x) = k.position().parameter else { panic!("遗漏直段") };
                assert_eq!(x.compare(t).unwrap(), Equal);
            }
        }
    }
}

#[test]
fn mixed_route_matches_each_original_map_with_both_join_coordinates() {
    let wait = [p(3, 4); 2];
    let back = [p(3, 4), p(5, 0)];
    let pieces = [Arc(arc()), Line(wait), Line(back), Circle(circle())];
    let targets = [
        target(4, 3), target(4, 3), target(-3, 4), target(30, 1),
        ClearanceObstacle { support: ClearanceSupport::Point(p(4, 3)), threshold_nm: 0 },
        ClearanceObstacle { support: ClearanceSupport::Fragment(arc()), threshold_nm: 0 },
        ClearanceObstacle { support: ClearanceSupport::Circle { center: p(-1, 0), through: p(1, 1) }, threshold_nm: 2 },
    ];
    let mut expected = Vec::new();
    let short = arc_obstacle_map(arc(), &targets).unwrap();
    for e in short.iter() { expected.push((0, RouteParameter::Circular(e.parameter()), e.at(), e.after())); }
    for (i, source) in [(1, wait), (2, back)] {
        let part = segment_obstacle_map(source, &targets).unwrap();
        for e in part.iter() { expected.push((i, RouteParameter::Line(e.parameter()), e.at(), e.after())); }
    }
    let part = circle_obstacle_map(circle(), &targets).unwrap();
    for e in part.iter() { expected.push((3, RouteParameter::Circular(e.parameter()), e.at(), e.after())); }
    for domain in [Travel, Loop] {
        let map = route_margin_profile(&pieces, domain, &targets).unwrap();
        assert!(core::ptr::eq(map.targets(), &targets[..]));
        assert_eq!(map.len(), expected.len() - if domain == Loop { 4 } else { 3 });
        assert_eq!(map.cost().borrowed_bytes,
            (core::mem::size_of_val(&pieces) + core::mem::size_of_val(&targets)) as u64);
        let mut index = 0;
        for &(piece, parameter, at, after) in &expected {
            let hit = map.locate(RoutePosition { piece, parameter }).unwrap();
            assert!(hit.is_event());
            assert_eq!(hit.position().piece, piece);
            assert_eq!(hit.group_index(), index % map.len());
            assert_eq!(Some(hit.relation()), at.minimum_margin());
            let k = hit.knot();
            if let Some(next) = after {
                assert_eq!(k.after(), next.minimum_margin());
                assert_eq!(k.position().piece, piece);
                index += 1;
            } else if piece < 3 || domain == Loop {
                assert_eq!(k.incoming().unwrap().piece, piece);
            } else {
                assert_eq!(k.after(), None);
            }
        }
    }
}

#[test]
fn wrap_is_joined_only_in_the_periodic_domain() {
    let pieces = [Line([p(0, 0), p(10, 0)]), Line([p(10, 0), p(0, 0)])];
    let targets = [target(1, 2), target(9, 3)];
    for domain in [Travel, Loop] {
        let profile = route_margin_profile(&pieces, domain, &targets).unwrap();
        let blocked = profile.feasible(Rule::StrictlyLess).unwrap();
        assert_eq!(blocked.len(), if domain == Loop { 2 } else { 3 });
        let run = blocked.get(0).unwrap();
        assert_eq!(run.wraps(), domain == Loop);
        assert!(!run.is_full_loop() && !run.includes_end());
        assert_eq!(run.includes_start(), domain == Travel);
        let at_zero = blocked.locate(line(0, 0, 1)).unwrap().unwrap();
        let at_end = blocked.locate(line(1, 1, 1)).unwrap().unwrap();
        assert_eq!(at_zero.group_index() == at_end.group_index(), domain == Loop);
        assert!(blocked.locate(line(1, 1, 2)).unwrap().is_none());
    }
}

#[test]
fn no_pairs_preserve_the_actual_arc_end_and_full_period() {
    let pieces = [Arc(arc()), Line([p(3, 4), p(5, 0)]), Circle(circle())];
    let targets = [target(100, 3), target(-20, 5)];
    let profile = route_margin_profile(&pieces, Loop, &targets).unwrap();
    assert_eq!(profile.len(), 3);
    assert!(profile.iter().all(|k| k.at() == Greater && k.after() == Some(Greater)));
    let RouteParameter::Circular(t) = profile.get(1).unwrap().incoming().unwrap().parameter
        else { panic!("应有弧尾") };
    assert_eq!(t.compare_ratio(1, 2).unwrap(), Equal);
    assert!(profile.feasible(Rule::StrictlyGreater).unwrap().get(0).unwrap().is_full_loop());
    assert!(profile.feasible(Rule::Equal).unwrap().is_empty());
}

#[test]
fn empty_group_invalid_origin_and_requested_cancellation_are_distinct() {
    let a = p(0, 0);
    let pieces = [Line([a; 2])];
    let bad = ClearanceObstacle { support: ClearanceSupport::Circle { center: a, through: a }, threshold_nm: 0 };
    for (batch, index) in [(&[][..], None), (&[target(20, 0), bad], Some(1))] {
        let e = route_margin_profile(&pieces, Loop, batch).err().unwrap();
        assert_eq!((e.code, e.stage, e.input_index),
            (ErrorCode::ContractMismatch, Some(ErrorStage::InputValidation), index));
    }
    let state = CancellationState::new();
    state.request_cancel();
    let e = route_margin_profile_with_cancel(&pieces, Travel, &[target(1, 0)], state.token()).err().unwrap();
    assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}
