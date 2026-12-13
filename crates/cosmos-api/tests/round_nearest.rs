use core::cmp::Ordering::Equal;
use cosmos_api::{
    ClearanceParameter, ClearancePoint, ClearanceSupport, Point, RawPoint32, RoundSupport, segment_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn at(start: Point, end: Point, n: u32, d: u32) -> ClearancePoint {
    let map = segment_obstacle_map([start, end], &[]).unwrap();
    map.locate(ClearanceParameter::from_ratio(n, d).unwrap()).unwrap().point()
}

fn wide(support: ClearanceSupport, diameter_nm: u32) -> RoundSupport {
    RoundSupport { support, diameter_nm }
}

fn disk(x: i32, diameter: u32) -> RoundSupport { wide(ClearanceSupport::Point(p(x, 0)), diameter) }

#[test]
fn unequal_positive_offsets_preserve_exact_ties_and_distinct_origins() {
    let center = at(p(0, 0), p(1, 0), 1, 2);
    // 净距依次为 1.5、1、空、1、1 nm。最近的非空圆心没有达到最小材料净距。
    let targets = [disk(4, 1), disk(6, 6), disk(1, 0), disk(5, 4), disk(6, 6)];
    let result = center.nearest_round_among(3, &targets);
    assert!(matches!(result, Ok(Some(_))), "异宽正净距必须保留全部精确并列");
    let hits = result.unwrap().unwrap();
    assert_eq!(hits.len(), 3);
    assert!(hits.iter().map(|(i, _)| i).eq([1, 3, 4]));
    for (i, feet) in hits.iter() {
        let width = targets[i as usize].diameter_nm;
        assert_eq!(feet.compare_round_clearance_nm(3, width, 1).unwrap(), Some(Equal));
    }
    assert!(hits.get(3).is_none());
}

use cosmos_api::{
    ArcDirection::{Clockwise, Counterclockwise}, CancellationState, CircleTraversal,
    ClearanceFootKind::{BothEndpoints, Radial, SegmentInterior, WholeSupport},
    ClearanceObstacle, DirectedFragment, ErrorCode, ErrorStage, circle_obstacle_map,
};

fn ring(x: i32, y: i32, dx: i32, dy: i32, diameter: u32) -> RoundSupport {
    wide(ClearanceSupport::Circle { center: p(x, y), through: p(x + dx, y + dy) }, diameter)
}

#[test]
fn overlap_contact_and_a_centered_annulus_tie_at_zero_without_signed_ranking() {
    let center = at(p(0, 0), p(0, 0), 0, 1);
    let targets = [
        disk(0, 10), disk(3, 4), disk(0, 0), ring(0, 0, 5, 0, 8), disk(-100, 1), disk(3, 4),
    ];
    let hits = center.nearest_round_among(2, &targets).unwrap().unwrap();
    assert!(core::ptr::eq(hits.targets(), &targets[..]));
    assert_eq!(hits.source_diameter_nm(), 2);
    assert_eq!(hits.source().compare_nm([0, 0]).unwrap(), [Equal; 2]);
    assert!(hits.iter().map(|(i, _)| i).eq([0, 1, 3, 5]));
    let feet = hits.get(2).unwrap().1;
    drop(hits);
    assert_eq!(feet.kind(), WholeSupport);
    assert_eq!(feet.compare_round_clearance_nm(2, 8, 0).unwrap(), Some(Equal));
}

#[test]
fn dependent_radicals_from_both_sides_of_circles_keep_their_exact_order() {
    let center = at(p(0, 0), p(1, 0), 0, 1);
    for k in [1, 10_000_000] {
        let w = 2 * k as u32;
        // 第一、三项中心距均为 (10−√2)k，第四项为 (9−√2)k。
        // 第二项的半径小 0.5 nm，即使统一放大几何后也不能归并。
        let a = ring(10*k, 0, k, k, 2*w);
        let b = ring(k, k, 10*k, 0, 2*w);
        let c = ring(9*k, 0, k, k, w);
        let d = RoundSupport { diameter_nm: w-1, ..c };
        for targets in [[a, d, b, c], [c, d, a, b]] {
            let result = center.nearest_round_among(w, &targets).unwrap().unwrap();
            assert!(result.iter().map(|(i, f)| (i, f.kind())).eq([(0, Radial), (2, Radial), (3, Radial)]));
        }
    }
}

#[test]
fn mixed_equal_widths_agree_with_the_unbuffered_nearest_sources_at_positive_gaps() {
    let center = at(p(-4, 0), p(-4, 0), 1, 2);
    let arc = ClearanceSupport::Fragment(DirectedFragment::Arc {
        center: [0, 0], start: [0, 3], end: [0, -3], direction: Clockwise,
    });
    let seg = ClearanceSupport::Fragment(DirectedFragment::Segment { start: [1, -2], end: [1, 2] });
    let plain = [arc, seg, ClearanceSupport::Point(p(2, 0))];
    let targets = plain.map(|s| wide(s, 2));
    let a = center.nearest_among(&plain).unwrap().unwrap();
    let b = center.nearest_round_among(2, &targets).unwrap().unwrap();
    assert!(a.iter().map(|(i, f)| (i, f.kind())).eq(b.iter().map(|(i, f)| (i, f.kind()))));
    assert!(b.iter().map(|(i, f)| (i, f.kind())).eq([(0, BothEndpoints), (1, SegmentInterior)]));
    // 加一处圆心距离 20、半径 14 的圆，中心支撑距离 6，线宽多 2 时仍是同一净距。
    let mixed = [targets[0], ring(16, 0, 14, 0, 4), targets[1]];
    assert_eq!(center.nearest_round_among(2, &mixed).unwrap().unwrap().len(), 3);
}

#[test]
fn an_actual_algebraic_position_and_extreme_widths_do_not_change_the_units() {
    let origin = p(0, 0);
    let path = CircleTraversal { center: p(5, 0), start: origin, direction: Counterclockwise };
    let first = ring(0, 0, 1, 1, 1);
    let input = [ClearanceObstacle { support: first.support, threshold_nm: 3 }];
    let map = circle_obstacle_map(path, &input).unwrap();
    let t = map.get(1).unwrap().parameter();
    assert_ne!(t.parts().h, 0);
    let center = map.locate(t).unwrap().point();
    // 到圆周为 3，至行程圆心为 5，至原点为 3+√2。
    let targets = [first, disk(0, 3), disk(5, 5)];
    let hits = center.nearest_round_among(1, &targets).unwrap().unwrap();
    assert!(hits.iter().map(|(i, _)| i).eq([0, 2]));
    let m = 1_000_000_000;
    let start = p(-m, -m);
    let edge = at(start, start, 0, 1);
    let disks = [
        wide(ClearanceSupport::Point(p(m, m)), u32::MAX),
        wide(ClearanceSupport::Point(p(m, m)), u32::MAX - 1),
        wide(ClearanceSupport::Point(p(m, m)), 1),
    ];
    assert!(edge.nearest_round_among(1, &disks).unwrap().unwrap().iter().map(|(i, _)| i).eq([0]));
    assert_eq!(edge.nearest_round_among(u32::MAX, &disks).unwrap().unwrap().len(), 2);
}

#[test]
fn empty_sides_still_check_original_input_and_cancellation() {
    let center = at(p(1, 1), p(3, 4), 1, 3);
    let bad = [disk(7, 2), disk(1, 0), ring(0, 0, 0, 0, 0)];
    for d in [0, 1] {
        assert!(center.nearest_round_among(d, &[]).unwrap().is_none());
        assert!(center.nearest_round_among(d, &[disk(0, 0)]).unwrap().is_none());
        let error = center.nearest_round_among(d, &bad).err().unwrap();
        assert_eq!((error.code, error.input_index), (ErrorCode::ContractMismatch, Some(2)));
        let state = CancellationState::new();
        state.request_cancel();
        let error = center.nearest_round_among_with_cancel(d, &[], state.token()).err().unwrap();
        assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    }
    assert!(center.nearest_round_among(0, &[disk(1, 2)]).unwrap().is_none());
}

#[test]
fn axial_circles_reduce_to_integer_gaps_even_when_their_center_distances_reverse() {
    let center = at(p(0, 0), p(1, 0), 0, 1);
    // 轴向圆心到圆周的距离恰为 |x−r|。第二项距离恒为 5，首项为 6。
    // 右侧圆半径远大于净距，消根中的常数项可为负。
    for (x, r) in [(20, 15), (15, 20)] {
        for (y, s) in [(9, 3), (3, 9)] {
            for d in [3, 4, 5] {
                let targets = [ring(y, 0, s, 0, d), ring(x, 0, r, 0, 2)];
                let best = center.nearest_round_among(2, &targets).unwrap().unwrap();
                let expected: &[u32] = match d { 3 => &[1], 4 => &[0, 1], _ => &[0] };
                assert!(best.iter().map(|(i, _)| i).eq(expected.iter().copied()));
            }
        }
    }
}
