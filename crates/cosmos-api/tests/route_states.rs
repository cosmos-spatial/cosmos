use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    ClearanceCondition, ClearanceObstacle, ClearanceParameter, ClearanceSupport, Point, RawPoint32,
    RouteDomain::Travel, RouteParameter, RoutePiece::Line, RoutePosition, route_margin_profile,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }
fn target(x: i32, y: i32, threshold_nm: u32) -> ClearanceObstacle {
    ClearanceObstacle { support: ClearanceSupport::Point(p(x, y)), threshold_nm }
}
fn line(piece: u32, n: u32, d: u32) -> RoutePosition {
    RoutePosition { piece, parameter: RouteParameter::Line(ClearanceParameter::from_ratio(n, d).unwrap()) }
}

#[test]
fn an_active_violation_preserves_all_other_contacts_and_original_numbers() {
    let pieces = [Line([p(0, 0), p(10, 0)])];
    let a = target(2, 0, 3);
    let targets = [a, target(5, 0, 1), target(9, 0, 4), a, target(10, 0, 4)];
    let profile = route_margin_profile(&pieces, Travel, &targets).unwrap();
    let bad = profile.feasible(ClearanceCondition::StrictlyLess).unwrap();
    let pos = bad.locate(line(0, 1, 2)).unwrap().unwrap();
    let states = pos.states();
    assert!(states.is_ok(), "应保留被严格小于遮蔽的全部等号");
    let states = states.unwrap();
    assert_eq!(states.iter().map(|(j, v, _)| (j, v)).collect::<Vec<_>>(),
        [(0, Equal), (1, Less), (2, Equal), (3, Equal), (4, Greater)]);
    let counts = states.counts();
    assert_eq!((counts.less(), counts.equal(), counts.greater()), (1, 3, 1));
    assert_eq!(counts.minimum_margin(), Some(pos.relation()));
    assert_eq!(states.location().group_index(), pos.group_index());
    assert!(core::ptr::eq(states.targets(), &targets[..]));
    assert!(states.get(targets.len()).is_none());
}

use cosmos_api::{
    ArcClearanceParameter, ArcDirection::Counterclockwise, CancellationState, CircleTraversal,
    ClearanceFootKind::{BothEndpoints, End, Radial, SegmentInterior, Start, WholeSupport},
    DirectedFragment, ErrorCode, ErrorStage, RouteDomain::Loop, RoutePiece::{Arc, Circle},
    route_clearance_profile,
};

fn obstacle(support: ClearanceSupport, threshold_nm: u32) -> ClearanceObstacle {
    ClearanceObstacle { support, threshold_nm }
}

fn upper() -> DirectedFragment {
    DirectedFragment::Arc {
        start: [5, 0], end: [-5, 0], center: [0, 0], direction: Counterclockwise,
    }
}

#[test]
fn feet_follow_the_real_query_within_one_open_cell_and_outlive_the_profile() {
    let get = |x: u32| {
        let pieces = [Line([p(0, 0), p(10, 0)])];
        let targets = [obstacle(ClearanceSupport::Fragment(DirectedFragment::Segment {
            start: [0, 3], end: [10, 3],
        }), 3)];
        let map = route_margin_profile(&pieces, Travel, &targets).unwrap();
        let location = map.locate(line(0, x, 10)).unwrap();
        assert!(!location.is_event());
        let all = location.states().unwrap();
        let (order, feet) = all.get(0).unwrap();
        assert_eq!((order, feet.kind()), (Equal, SegmentInterior));
        (location.group_index(), feet)
    };
    let (i, a) = get(2);
    let (j, b) = get(7);
    assert_eq!(i, j);
    for (feet, x) in [(a, 2), (b, 7)] {
        assert_eq!(feet.source().compare_nm([x, 0]).unwrap(), [Equal; 2]);
        assert_eq!(feet.get(0).unwrap().compare_nm([x, 3]).unwrap(), [Equal; 2]);
    }
}

#[test]
fn a_center_keeps_the_whole_support_and_an_exterior_bisector_keeps_both_ends() {
    let pieces = [Line([p(0, -12), p(0, 0)])];
    let targets = [
        obstacle(ClearanceSupport::Fragment(upper()), 13),
        obstacle(ClearanceSupport::Circle { center: p(0, 0), through: p(3, 4) }, 5),
    ];
    let map = route_margin_profile(&pieces, Travel, &targets).unwrap();
    let first = map.locate(line(0, 0, 1)).unwrap().states().unwrap();
    let (v, feet) = first.get(0).unwrap();
    assert_eq!((v, feet.kind(), feet.finite_count()), (Equal, BothEndpoints, Some(2)));
    assert_eq!(feet.get(0).unwrap().kind(), Start);
    assert_eq!(feet.get(1).unwrap().kind(), End);
    assert_eq!(first.get(1).unwrap().1.kind(), Radial);
    let last = map.locate(line(0, 1, 1)).unwrap().states().unwrap();
    assert_eq!(last.get(0).unwrap().0, Less);
    assert_eq!(last.get(1).unwrap().0, Equal);
    for (_, _, family) in last.iter() {
        assert_eq!((family.kind(), family.finite_count()), (WholeSupport, None));
        assert!(family.get(0).is_none());
    }
}

#[test]
fn original_coordinates_on_both_sides_of_a_join_and_a_periodic_cut_are_retained() {
    let pieces = [Line([p(-5, 0), p(5, 0)]), Arc(upper())];
    let targets = [
        target(0, 0, 5), target(5, 0, 0), target(-5, 0, 0),
        obstacle(ClearanceSupport::Fragment(DirectedFragment::Segment { start: [-3, 0], end: [3, 0] }), 2),
    ];
    let map = route_margin_profile(&pieces, Loop, &targets).unwrap();
    let mut joins = 0;
    for k in map.iter() {
        let Some(incoming) = k.incoming() else { continue; };
        let outgoing = k.position();
        let a = map.locate(incoming).unwrap().states().unwrap();
        let b = map.locate(outgoing).unwrap().states().unwrap();
        assert_eq!(a.location().position().piece, incoming.piece);
        assert_eq!(b.location().position().piece, outgoing.piece);
        assert_eq!(a.location().group_index(), b.location().group_index());
        assert_eq!(a.counts(), b.counts());
        for ((i, x, left), (j, y, right)) in a.iter().zip(b.iter()) {
            assert_eq!((i, x, left.kind()), (j, y, right.kind()));
        }
        let end = if incoming.piece == 0 { End } else { Start };
        assert_eq!(a.get(3).unwrap().1.kind(), end);
        joins += 1;
    }
    assert_eq!(joins, 2);
}

#[test]
fn algebraic_line_and_circular_events_agree_with_every_individual_profile() {
    let pieces = [
        Line([p(-5, 0), p(5, 0)]),
        Circle(CircleTraversal { center: p(0, 0), start: p(5, 0), direction: Counterclockwise }),
    ];
    let targets = [
        target(0, 3, 4), target(-2, 1, 3), target(1, 0, u32::MAX),
        obstacle(ClearanceSupport::Fragment(upper()), 2),
        obstacle(ClearanceSupport::Circle { center: p(2, 1), through: p(4, 2) }, 1),
        obstacle(ClearanceSupport::Fragment(DirectedFragment::Segment { start: [3, 1], end: [-1, 4] }), 2),
    ];
    let map = route_margin_profile(&pieces, Travel, &targets).unwrap();
    let singles = targets.map(|t| route_clearance_profile(&pieces, Travel, t).unwrap());
    let mut interior = [0; 2];
    for k in map.iter() {
        let position = k.position();
        let states = map.locate(position).unwrap().states().unwrap();
        if k.incoming().is_none() && k.after().is_some() {
            interior[position.piece as usize] += 1;
        }
        assert_eq!(states.len(), targets.len());
        assert_eq!(states.counts().minimum_margin(), Some(k.at()));
        for (j, v, feet) in states.iter() {
            let direct = singles[j as usize].locate(position).unwrap();
            assert_eq!(direct.relation(), v);
            assert_eq!(feet.kind(), direct.point().nearest_on(targets[j as usize].support).unwrap().kind());
        }
    }
    assert!(interior[0] > 1 && interior[1] > 0);
    let parameter = ArcClearanceParameter::from_chart_ratio(1, 2, 7).unwrap();
    let pos = RoutePosition { piece: 1, parameter: RouteParameter::Circular(parameter) };
    let found = map.locate(pos).unwrap();
    let states = found.states().unwrap();
    for (j, v, _) in states.iter() {
        assert_eq!(singles[j as usize].locate(pos).unwrap().relation(), v);
    }
    let state = CancellationState::new();
    state.request_cancel();
    let e = found.states_with_cancel(state.token()).err().unwrap();
    assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}
