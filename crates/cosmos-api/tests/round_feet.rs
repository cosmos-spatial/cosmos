use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    ClearanceParameter, ClearancePoint, ClearanceSupport, Point, RawPoint32, segment_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn at(path: [Point; 2], n: u32, d: u32) -> ClearancePoint {
    let map = segment_obstacle_map(path, &[]).unwrap();
    map.locate(ClearanceParameter::from_ratio(n, d).unwrap()).unwrap().point()
}

#[test]
fn a_half_nanometer_center_and_odd_diameter_give_an_integer_material_gap() {
    let a = at([p(0, 0), p(1, 0)], 1, 2);
    let feet = a.nearest_on(ClearanceSupport::Point(p(5, 0))).unwrap();
    // 中心距 4.5 nm，两个半径分别为 1.5 和 1 nm。
    let result = feet.compare_round_clearance_nm(3, 2, 2);
    assert_eq!(result.ok(), Some(Some(Equal)), "半纳米不能提前舍入");
    assert_eq!(feet.compare_round_clearance_nm(3, 1, 2).unwrap(), Some(Greater));
    assert_eq!(feet.compare_round_clearance_nm(3, 3, 2).unwrap(), Some(Less));
}

use cosmos_api::{
    ArcClearanceParameter, ArcDirection::{Clockwise, Counterclockwise}, CancellationState, CircleTraversal,
    ClearanceFootKind::{BothEndpoints, Radial, WholeSupport}, ClearanceObstacle, DirectedFragment,
    ErrorCode, ErrorStage, circle_obstacle_map, compare_round_segment_clearance,
};

fn circle(center: Point, through: Point) -> ClearanceSupport {
    ClearanceSupport::Circle { center, through }
}

#[test]
fn exact_integral_centers_match_the_segment_predicate_even_at_zero() {
    let a = p(-2, 0);
    let b = p(4, 0);
    let segment = ClearanceSupport::Fragment(DirectedFragment::Segment { start: [-2, 0], end: [4, 0] });
    for q in [p(0, 3), p(-5, 4), p(7, 0), p(1, 0)] {
        let feet = at([q; 2], 1, 2).nearest_on(segment).unwrap();
        for (d, w) in [(0, 5), (5, 0), (1, 2), (3, 3), (7, 1), (u32::MAX, 1)] {
            for limit in [0, 1, 2, u32::MAX] {
                let expected = compare_round_segment_clearance([q; 2], d, [a, b], w, limit);
                assert_eq!(feet.compare_round_clearance_nm(d, w, u64::from(limit)).unwrap(), expected);
            }
        }
    }
}

#[test]
fn a_buffered_circle_can_retain_a_hole_or_cover_the_center() {
    let o = p(0, 0);
    let ring = circle(o, p(5, 0));
    let center = at([o; 2], 0, 1).nearest_on(ring).unwrap();
    assert_eq!(center.kind(), WholeSupport);
    assert_eq!(center.compare_round_clearance_nm(1, 1, 4).unwrap(), Some(Equal));
    assert_eq!(center.compare_round_clearance_nm(1, 9, 0).unwrap(), Some(Equal));
    assert_eq!(center.compare_round_clearance_nm(1, 10, 0).unwrap(), Some(Equal));
    assert_eq!(center.compare_round_clearance_nm(1, 10, 1).unwrap(), Some(Less));
    let outer = at([p(7, 0), p(8, 0)], 1, 2).nearest_on(ring).unwrap();
    assert_eq!(outer.kind(), Radial);
    assert_eq!(outer.compare_round_clearance_nm(1, 2, 1).unwrap(), Some(Equal));
    let inner = at([p(2, 0), p(3, 0)], 1, 2).nearest_on(ring).unwrap();
    assert_eq!(inner.compare_round_clearance_nm(2, 1, 1).unwrap(), Some(Equal));
}

#[test]
fn both_arc_caps_and_a_nested_radical_event_keep_their_original_feet() {
    let arc = ClearanceSupport::Fragment(DirectedFragment::Arc {
        center: [0, 0], start: [0, 3], end: [0, -3], direction: Clockwise,
    });
    let ends = at([p(-1, 0); 2], 1, 3).nearest_on(arc).unwrap();
    assert_eq!(ends.kind(), BothEndpoints);
    // 中心距离 √10，扣除两个半径后介于 1 和 2 之间。
    assert_eq!(ends.compare_round_clearance_nm(2, 2, 1).unwrap(), Some(Greater));
    assert_eq!(ends.compare_round_clearance_nm(2, 2, 2).unwrap(), Some(Less));
    assert_eq!(ends.finite_count(), Some(2));

    let path = CircleTraversal { center: p(5, 0), start: p(0, 0), direction: Counterclockwise };
    let support = circle(p(0, 0), p(1, 1));
    let map = circle_obstacle_map(path, &[ClearanceObstacle { support, threshold_nm: 3 }]).unwrap();
    let t = map.get(1).unwrap().parameter();
    assert_ne!(t.parts().h, 0);
    let feet = map.locate(t).unwrap().point().nearest_on(support).unwrap();
    assert_eq!(feet.kind(), Radial);
    assert_eq!(feet.compare_distance_nm(3).unwrap(), Equal);
    assert_eq!(feet.compare_round_clearance_nm(1, 1, 2).unwrap(), Some(Equal));
    assert_eq!(feet.compare_round_clearance_nm(1, 2, 2).unwrap(), Some(Less));
    assert_eq!(feet.compare_round_clearance_nm(1, 2, 1).unwrap(), Some(Greater));
}

#[test]
fn the_largest_diameters_and_threshold_keep_the_full_width() {
    let m = 1_000_000_000;
    let source = CircleTraversal { center: p(-m, -m), start: p(m, m), direction: Counterclockwise };
    let map = circle_obstacle_map(source, &[]).unwrap();
    let pos = map.locate(ArcClearanceParameter::from_chart_ratio(1, 1, 1).unwrap()).unwrap();
    let feet = pos.point().nearest_on(ClearanceSupport::Point(p(m, m))).unwrap();
    // 实际位置在 (−3m,−3m)。四倍中心距离平方是 128m²。
    for s in [0u64, 1_361_886_954, 1_361_886_955, u32::MAX as u64] {
        let h = 2 * (u128::from(u32::MAX) + u128::from(s));
        let actual = feet.compare_round_clearance_nm(u32::MAX, u32::MAX, s).unwrap();
        assert_eq!(actual, Some((128 * (m as u128).pow(2)).cmp(&(h*h))));
    }
    assert_eq!(feet.compare_round_clearance_nm(1, 1, u64::MAX).unwrap(), Some(Less));
    assert_eq!(feet.compare_round_clearance_nm(0, 1, u64::MAX).unwrap(), None);
    let state = CancellationState::new();
    state.request_cancel();
    for d in [0, 1] {
        let e = feet.compare_round_clearance_nm_with_cancel(d, 1, u64::MAX, state.token()).unwrap_err();
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    }
}
