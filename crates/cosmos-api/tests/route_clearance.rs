use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    ClearanceObstacle, ClearanceSupport, Point, RawPoint32, RouteDomain::{Loop, Travel},
    RouteParameter, RoutePiece::Line, route_clearance_profile,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn obstacle(point: Point, threshold_nm: u32) -> ClearanceObstacle {
    ClearanceObstacle { support: ClearanceSupport::Point(point), threshold_nm }
}

#[test]
fn one_contact_preserves_both_original_ends_and_the_outgoing_side() {
    let [a, b, c] = [0, 2, 4].map(|x| p(x, 0));
    let path = [Line([a, b]), Line([b, c])];
    let result = route_clearance_profile(&path, Travel, obstacle(a, 2));
    assert!(result.is_ok(), "连续两段应交付同一个接头");
    let result = result.unwrap();
    assert_eq!(result.len(), 3);
    assert_eq!(result.get(0).unwrap().after(), Some(Less));
    let join = result.get(1).unwrap();
    assert_eq!((join.at(), join.after()), (Equal, Some(Greater)));
    let (left, right) = (join.incoming().unwrap(), join.position());
    assert_eq!((left.piece, right.piece), (0, 1));
    let (RouteParameter::Line(x), RouteParameter::Line(y)) = (left.parameter, right.parameter)
        else { panic!("两侧都应是直段") };
    assert_eq!(x.compare_ratio(1, 1).unwrap(), Equal);
    assert_eq!(y.compare_ratio(0, 1).unwrap(), Equal);
    assert_eq!(result.get(2).unwrap().after(), None);
    assert!(result.get(3).is_none());
}

use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, CircleTraversal, DirectedFragment,
    ErrorCode, ErrorStage, RoutePiece::{Arc, Circle}, route_clearance_profile_with_cancel,
};

fn short_arc() -> DirectedFragment {
    DirectedFragment::Arc {
        start: [5, 0], end: [3, 4], center: [0, 0], direction: Counterclockwise,
    }
}

fn lap() -> CircleTraversal {
    CircleTraversal { center: p(0, 0), start: p(5, 0), direction: Counterclockwise }
}

#[test]
fn line_and_arc_roots_share_workspace_and_keep_the_short_tail() {
    let path = [
        Line([p(-5, 0), p(5, 0)]), Arc(short_arc()), Line([p(3, 4), p(0, 3)]),
    ];
    let result = route_clearance_profile(&path, Travel, obstacle(p(0, 3), 4)).unwrap();
    // 直段 x=±√7，弧内 (4,3)，弧尾 (3,4)。
    let states: Vec<_> = result.iter().map(|k| (k.at(), k.after())).collect();
    assert_eq!(states, [
        (Greater, Some(Greater)), (Equal, Some(Less)), (Equal, Some(Greater)),
        (Greater, Some(Greater)), (Equal, Some(Less)), (Less, Some(Less)), (Less, None),
    ]);
    let seam = result.get(5).unwrap();
    assert_eq!(seam.position().piece, 2);
    let end = seam.incoming().unwrap();
    assert_eq!(end.piece, 1);
    for (pos, denominator) in [(result.get(4).unwrap().position(), 3), (end, 2)] {
        let RouteParameter::Circular(t) = pos.parameter else { panic!("缺少圆弧坐标") };
        assert_eq!(t.chart_index(), 0);
        assert_eq!(t.compare_ratio(1, denominator).unwrap(), Equal);
    }
    let cost = result.cost();
    assert_eq!(cost.borrowed_bytes, core::mem::size_of_val(&path) as u64);
    assert!(cost.peak_controlled_bytes >= cost.borrowed_bytes + cost.result_allocation_bytes);
}

#[test]
fn one_lap_has_a_return_for_travel_and_a_wrapping_open_interval_for_a_loop() {
    let path = [Circle(lap())];
    let target = obstacle(lap().start, 0);
    let trip = route_clearance_profile(&path, Travel, target).unwrap();
    let ring = route_clearance_profile(&path, Loop, target).unwrap();
    assert_eq!((trip.len(), ring.len()), (2, 1));
    assert!(trip.iter().all(|k| k.at() == Equal && k.incoming().is_none()));
    assert_eq!(trip.get(1).unwrap().after(), None);
    let seam = ring.get(0).unwrap();
    assert_eq!((seam.at(), seam.after()), (Equal, Some(Greater)));
    for (id, chart, value) in [(seam.position(), 0, 0), (seam.incoming().unwrap(), 3, 1)] {
        assert_eq!(id.piece, 0);
        let RouteParameter::Circular(t) = id.parameter else { panic!("整周片坐标缺失") };
        assert_eq!(t.chart_index(), chart);
        assert_eq!(t.compare_ratio(value, 1).unwrap(), Equal);
    }
}

#[test]
fn closed_path_tracks_incoming_arc_and_keeps_outgoing_direction() {
    let path = [Line([p(3, 4), p(5, 0)]), Arc(short_arc())];
    let result = route_clearance_profile(&path, Loop, obstacle(p(3, 4), 0)).unwrap();
    assert_eq!(result.len(), 2);
    let first = result.get(0).unwrap();
    assert_eq!((first.at(), first.after()), (Equal, Some(Greater)));
    assert_eq!(result.get(1).unwrap().after(), Some(Greater));
    let RouteParameter::Circular(t) = first.incoming().unwrap().parameter else { panic!("缺少圆弧尾") };
    assert_eq!(t.compare_ratio(1, 2).unwrap(), Equal);
    assert_eq!(first.position().piece, 0);
    assert_eq!(result.domain(), Loop);
    assert_eq!(result.pieces().len(), 2);
    assert_eq!(result.obstacle().threshold_nm, 0);
}

#[test]
fn a_stationary_piece_separates_two_visits_even_when_coordinates_coincide() {
    let a = p(0, 0);
    let b = p(1, 0);
    let path = [Line([a, b]), Line([b, b]), Line([b, a])];
    let result = route_clearance_profile(&path, Loop, obstacle(b, 0)).unwrap();
    assert_eq!(result.len(), 3);
    assert_eq!(result.get(1).unwrap().after(), Some(Equal));
    assert_eq!(result.get(2).unwrap().after(), Some(Greater));
    for i in 1..3 {
        let k = result.get(i).unwrap();
        assert_eq!((k.position().piece, k.at()), (i as u32, Equal));
        assert_eq!(k.incoming().unwrap().piece, (i - 1) as u32);
    }
}

#[test]
fn two_crossings_of_the_same_point_have_different_original_numbers() {
    let [a, b, c, d] = [p(-2, -2), p(2, 2), p(-2, 2), p(2, -2)];
    let path = [Line([a, b]), Line([b, c]), Line([c, d])];
    let result = route_clearance_profile(&path, Travel, obstacle(p(0, 0), 0)).unwrap();
    assert_eq!(result.len(), 6);
    let hits: Vec<_> = result.iter().filter(|k| k.at() == Equal).map(|k| {
        assert!(k.incoming().is_none());
        assert_eq!(k.after(), Some(Greater));
        k.position().piece
    }).collect();
    assert_eq!(hits, [0, 2]);
}

#[test]
fn subdivision_at_an_isolated_root_keeps_one_contact_and_the_two_open_sides() {
    let [a, b, c] = [-5, 0, 5].map(|x| p(x, 0));
    let target = obstacle(p(0, 1), 1);
    let divided = [Line([a, b]), Line([b, c])];
    let whole = [Line([a, c])];
    let split = route_clearance_profile(&divided, Travel, target).unwrap();
    let single = route_clearance_profile(&whole, Travel, target).unwrap();
    assert_eq!(split.len(), 3);
    assert!(split.iter().map(|k| (k.at(), k.after())).eq(single.iter().map(|k| (k.at(), k.after()))));
    let contact = split.get(1).unwrap();
    assert_eq!((contact.at(), contact.after()), (Equal, Some(Greater)));
    assert!(contact.incoming().is_some() && single.get(1).unwrap().incoming().is_none());
}

#[test]
fn invalid_inputs_retain_the_piece_number_even_if_all_distances_are_strict() {
    let a = p(0, 0);
    let b = p(1, 0);
    let target = obstacle(a, u32::MAX);
    let line = Line([a, b]);
    let invalid = Arc(DirectedFragment::Segment { start: [1, 0], end: [2, 0] });
    let invalid_lap = Circle(CircleTraversal { start: b, center: b, ..lap() });
    for (path, domain, index) in [
        (&[][..], Travel, None), (&[line, line], Travel, Some(1)),
        (&[line], Loop, Some(0)), (&[line, invalid], Travel, Some(1)),
        (&[line, invalid_lap], Travel, Some(1)),
    ] {
        let err = route_clearance_profile(path, domain, target).err().unwrap();
        assert_eq!(err.code, ErrorCode::ContractMismatch);
        assert_eq!(err.stage, Some(ErrorStage::InputValidation));
        assert_eq!(err.input_index, index);
    }
    let bad = ClearanceObstacle { support: ClearanceSupport::Circle { center: a, through: a }, ..target };
    let e = route_clearance_profile(&[line], Travel, bad).err().unwrap();
    assert_eq!((e.code, e.input_index), (ErrorCode::ContractMismatch, None));
    let token = CancellationState::new();
    token.request_cancel();
    let e = route_clearance_profile_with_cancel(&[line], Travel, target, token.token()).err().unwrap();
    assert_eq!(e.code, ErrorCode::Cancelled);
}

#[test]
fn constant_classification_preserves_every_original_join_and_target_kind() {
    let path = [Arc(short_arc()), Line([p(3, 4), p(5, 0)]), Circle(lap())];
    for support in [
        ClearanceSupport::Fragment(short_arc()),
        ClearanceSupport::Circle { center: lap().center, through: lap().start },
    ] {
        let target = ClearanceObstacle { support, threshold_nm: u32::MAX };
        let result = route_clearance_profile(&path, Loop, target).unwrap();
        assert_eq!(result.len(), 3);
        for (i, k) in result.iter().enumerate() {
            assert_eq!(k.position().piece as usize, i);
            assert_eq!(k.incoming().unwrap().piece as usize, (i + 2) % 3);
            assert_eq!((k.at(), k.after()), (Less, Some(Less)));
        }
    }
}
