use cosmos_api::ClearanceFootKind::{BothEndpoints, End, Point as PointTarget, Radial, SegmentInterior, Start, WholeSupport};
use cosmos_api::{
    ArcDirection::{Clockwise, Counterclockwise}, ClearanceParameter, ClearancePoint, ClearanceSupport,
    DirectedFragment::{Arc, Segment}, Point, RawPoint32, segment_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn fixed(x: i32, y: i32) -> ClearancePoint {
    let map = segment_obstacle_map([p(x, y); 2], &[]).unwrap();
    map.locate(ClearanceParameter::from_ratio(1, 2).unwrap()).unwrap().point()
}

#[test]
fn both_endpoints_are_required_on_the_excluded_side_of_a_semicircle() {
    let upper = ClearanceSupport::Fragment(Arc {
        center: [0,0], start: [5,0], end: [-5,0], direction: Counterclockwise,
    });
    let feet = fixed(0,-1).nearest_on(upper);
    assert!(feet.is_ok());
    let feet = feet.unwrap();
    assert_eq!(feet.kind(), BothEndpoints);
    assert_eq!(feet.finite_count(), Some(2));
    assert_eq!(fixed(-1,-4).nearest_on(upper).unwrap().kind(), End);
    assert_eq!(fixed(1,-4).nearest_on(upper).unwrap().kind(), Start);
    assert_eq!(fixed(0,4).nearest_on(upper).unwrap().kind(), Radial);
    assert_eq!(fixed(-2,0).nearest_on(upper).unwrap().kind(), End);
}

#[test]
fn the_center_returns_the_whole_support_without_an_arbitrary_representative() {
    let center = fixed(1,2);
    let arc = ClearanceSupport::Fragment(Arc {
        center: [1,2], start: [2,3], end: [0,3], direction: Clockwise,
    });
    let circle = ClearanceSupport::Circle { center: p(1,2), through: p(2,3) };
    for target in [arc, circle] {
        let all = center.nearest_on(target).unwrap();
        assert_eq!((all.kind(), all.finite_count()), (WholeSupport, None));
        assert_eq!(all.source().compare_nm([1,2]).unwrap(), [core::cmp::Ordering::Equal; 2]);
    }
    assert_eq!(fixed(2,3).nearest_on(arc).unwrap().kind(), Start);
    assert_eq!(fixed(2,3).nearest_on(circle).unwrap().kind(), Radial);
    assert_eq!(fixed(2,3).nearest_on(ClearanceSupport::Point(p(4,6))).unwrap().kind(), PointTarget);
}

#[test]
fn the_polar_cut_and_the_opposite_ray_do_not_create_false_endpoints() {
    let short = ClearanceSupport::Fragment(Arc {
        center: [0,0], start: [3,-4], end: [3,4], direction: Counterclockwise,
    });
    let reversed = ClearanceSupport::Fragment(Arc {
        center: [0,0], start: [3,4], end: [3,-4], direction: Clockwise,
    });
    let major = ClearanceSupport::Fragment(Arc {
        center: [0,0], start: [3,-4], end: [3,4], direction: Clockwise,
    });
    for (pos, a, b, c) in [
        ([1,0], Radial, Radial, BothEndpoints),
        ([-1,0], BothEndpoints, BothEndpoints, Radial),
        ([6,-8], Start, End, Start),
        ([-3,4], End, Start, Radial),
        ([-3,-4], Start, End, Radial),
        ([1,2], End, Start, Radial),
    ] {
        let got = [short, reversed, major].map(|target| fixed(pos[0], pos[1]).nearest_on(target).unwrap().kind());
        assert_eq!(got, [a,b,c]);
    }
}

#[test]
fn nearest_features_change_inside_one_constant_clearance_interval() {
    use cosmos_api::ClearanceObstacle;
    let support = ClearanceSupport::Fragment(Segment { start: [2,1], end: [6,1] });
    let map = segment_obstacle_map([p(0,0), p(8,0)], &[ClearanceObstacle { support, threshold_nm: 0 }]).unwrap();
    assert_eq!(map.len(), 2);
    for (k, kind) in [(1,Start), (2,Start), (3,SegmentInterior), (6,End), (7,End)] {
        let query = map.locate(ClearanceParameter::from_ratio(k, 8).unwrap()).unwrap();
        assert!(!query.is_event());
        let feet = query.point().nearest_on(support).unwrap();
        assert_eq!((feet.kind(), feet.finite_count()), (kind, Some(1)));
    }
}

#[test]
fn nonrational_positions_and_full_scale_angular_tests_keep_exact_signs() {
    use cosmos_api::{ArcClearanceParameter, CircleTraversal, ClearanceObstacle, circle_obstacle_map};
    let circle = ClearanceSupport::Circle { center: p(0,0), through: p(1,1) };
    let line = segment_obstacle_map([p(0,1),p(4,1)], &[
        ClearanceObstacle { support: circle, threshold_nm: 1 },
    ]).unwrap();
    let exit = line.locate(line.get(1).unwrap().parameter()).unwrap().point();
    // x=√(2+2√2) 位于 2 与 3 之间。
    let segment = ClearanceSupport::Fragment(Segment { start: [2,0], end: [3,0] });
    assert_eq!(exit.nearest_on(segment).unwrap().kind(), SegmentInterior);

    let m = 1_000_000_000;
    let path = CircleTraversal { center: p(-m,-m), start: p(m,m), direction: Clockwise };
    let map = circle_obstacle_map(path, &[]).unwrap();
    let opposite = map.locate(ArcClearanceParameter::from_chart_ratio(1,1,1).unwrap()).unwrap().point();
    let diagonal = ClearanceSupport::Fragment(Segment { start: [m,m], end: [-m,-m] });
    assert_eq!(opposite.nearest_on(diagonal).unwrap().kind(), End);
    let normal = ClearanceSupport::Fragment(Segment { start: [m,-m], end: [-m,m] });
    assert_eq!(opposite.nearest_on(normal).unwrap().kind(), SegmentInterior);

    let path = CircleTraversal { center: p(0,0), start: p(5,0), direction: Counterclockwise };
    let ring = ClearanceSupport::Circle { center: p(5,0), through: p(6,1) };
    let events = circle_obstacle_map(path, &[ClearanceObstacle { support: ring, threshold_nm: 1 }]).unwrap();
    let oblique = ClearanceSupport::Fragment(Segment { start: [3,3], end: [4,4] });
    // 第一象限中两次相交的 x+y 分别在 (5,6) 和 (6,7)，投影分界为 6。
    for (index, kind) in [(1, Start), (2, SegmentInterior)] {
        let point = events.locate(events.get(index).unwrap().parameter()).unwrap().point();
        assert_eq!(point.nearest_on(oblique).unwrap().kind(), kind);
    }
}

#[test]
fn invalid_support_and_entry_cancellation_have_distinct_outcomes() {
    use cosmos_api::{CancellationState, ErrorCode};
    let source = fixed(0,0);
    let bad = ClearanceSupport::Circle { center: p(0,0), through: p(0,0) };
    assert_eq!(source.nearest_on(bad).err().unwrap().code, ErrorCode::ContractMismatch);
    let state = CancellationState::new();
    state.request_cancel();
    assert_eq!(source.nearest_on_with_cancel(bad, state.token()).err().unwrap().code, ErrorCode::Cancelled);
}
