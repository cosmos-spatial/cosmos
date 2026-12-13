use core::cmp::Ordering::{Equal, Less};
use cosmos_api::{
    ArcDirection::Counterclockwise, ClearanceSupport, DirectedFragment, Point, RawPoint32,
    RoundClearanceTarget, RouteDomain::Travel, RoutePiece::Arc, route_round_clearance_hits,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn target(support: ClearanceSupport, diameter_nm: u32, threshold_nm: u64) -> RoundClearanceTarget {
    RoundClearanceTarget { support, diameter_nm, threshold_nm }
}

fn ring(x: i32, y: i32, r: i32) -> ClearanceSupport {
    ClearanceSupport::Circle { center: p(x, y), through: p(x + r, y) }
}

#[test]
fn a_round_trace_and_a_full_circle_keep_the_exact_radial_half_gap() {
    let pieces = [Arc(DirectedFragment::Arc {
        start: [0, -5], end: [0, 5], center: [0, 0], direction: Counterclockwise,
    })];
    // 到右侧整圆周的最小中心距为 12−5−3=4，内点径向达到。
    let circle = ring(12, 0, 3);
    let targets = [target(circle, 2, 1), target(circle, 3, 1), target(circle, 4, 1)];
    let result = route_round_clearance_hits(&pieces, Travel, 3, &targets);
    assert!(result.is_ok(), "解析弧与整圆加宽后须精确保留半纳米差");
    let hits = result.unwrap();
    assert!(hits.iter().map(|h| (h.target_index, h.piece_index, h.relation))
        .eq([(1, 0, Equal), (2, 0, Less)]));
    assert_eq!(hits.width_nm(), 3);
    assert!(core::ptr::eq(hits.targets(), &targets[..]));
}

use cosmos_api::{
    CancellationState, CircleTraversal, ClearanceFeet, ErrorCode, ErrorStage, RouteDomain::{self, Loop},
    RoutePadTarget, RoutePiece::{self, Circle, Line}, arc_nearest_positions, circle_nearest_positions,
    compare_round_segment_clearance, route_pad_clearance_hits, route_round_clearance_hits_with_cancel,
    segment_nearest_positions,
};

fn segment(a: [i32; 2], b: [i32; 2]) -> ClearanceSupport {
    ClearanceSupport::Fragment(DirectedFragment::Segment { start: a, end: b })
}

fn first(piece: RoutePiece, support: ClearanceSupport) -> ClearanceFeet {
    match piece {
        Line(path) => {
            let nearest = segment_nearest_positions(path, support).unwrap();
            nearest.at(nearest.get(0).unwrap().lower()).unwrap().unwrap()
        }
        Arc(arc) => {
            let nearest = arc_nearest_positions(arc, support).unwrap();
            nearest.at(nearest.get(0).unwrap().lower()).unwrap().unwrap()
        }
        Circle(circle) => {
            let nearest = circle_nearest_positions(circle, support).unwrap();
            nearest.at(nearest.get(0).unwrap().lower()).unwrap().unwrap()
        }
    }
}

// 对照公开的全部最近位置和足点读取。每次只查单片，不使用批量建盒和跨片归并。
fn check(path: &[RoutePiece], domain: RouteDomain, w: u32, targets: &[RoundClearanceTarget]) {
    let hits = route_round_clearance_hits(path, domain, w, targets).unwrap();
    let mut found = hits.iter();
    for (j, t) in targets.iter().enumerate() {
        let best = path.iter().copied().enumerate().filter_map(|(i, piece)| {
            first(piece, t.support).compare_round_clearance_nm(w, t.diameter_nm, t.threshold_nm)
                .unwrap().map(|order| (order, i as u32))
        }).min();
        if let Some((order @ (Less | Equal), piece)) = best {
            let hit = found.next().unwrap();
            assert_eq!((hit.target_index, hit.piece_index, hit.relation), (j as u32, piece, order));
        }
    }
    assert!(found.next().is_none());
}

#[test]
fn mixed_route_and_nonintegral_radii_match_the_original_nearest_components() {
    let path = [
        Line([p(-5, -5), p(0, -5)]),
        Arc(DirectedFragment::Arc {
            start: [0, -5], end: [0, 5], center: [0, 0], direction: Counterclockwise,
        }),
        Circle(CircleTraversal { center: p(1, 6), start: p(0, 5), direction: Counterclockwise }),
        Line([p(0, 5); 2]),
    ];
    let arc = ClearanceSupport::Fragment(DirectedFragment::Arc {
        start: [3, 4], end: [-3, 4], center: [0, 0], direction: Counterclockwise,
    });
    let targets = [
        target(ring(0, 0, 2), 1, 1), target(arc, 2, 0), target(arc, 0, u64::MAX),
        target(segment([6, -2], [7, 6]), 1, 0), target(segment([1, 8], [-3, 9]), 2, 2),
        target(ClearanceSupport::Point(p(-3, -2)), 3, 2), target(ring(9, 4, 2), 3, 2),
        target(arc, 2, 0), target(ring(-30, 0, 10), u32::MAX, u64::MAX),
    ];
    check(&path, Travel, 2, &targets);
    check(&path[2..], Loop, 1, &targets);
    check(&path[3..], Loop, 1, &targets);
}

#[test]
fn continuous_parallel_minima_and_reversals_match_round_segments() {
    let lines = [
        [p(-8, 0), p(2, 0)], [p(2, 0), p(6, 3)],
        [p(6, 3), p(2, 0)], [p(2, 0), p(-8, 0)],
    ];
    let pieces = lines.map(Line);
    let raw = [
        ([-4, 4], [8, 4], 2, 2), ([3, 0], [3, 9], 1, 0),
        ([-6, 3], [6, 3], 2, 1), ([-2, -4], [-4, -4], 3, 1),
        ([1_000_000_000, 1_000_000_000], [0, 999_999_999], u32::MAX, u32::MAX),
    ];
    let targets = raw.map(|(a, b, d, s)| target(segment(a, b), d, u64::from(s)));
    for w in [1, 2, 3, u32::MAX] {
        let hits = route_round_clearance_hits(&pieces, Loop, w, &targets).unwrap();
        let mut actual = hits.iter();
        for (j, &(a, b, d, s)) in raw.iter().enumerate() {
            let path = [a, b].map(|[x, y]| p(x, y));
            let best = lines.iter().enumerate().map(|(i, &line)| {
                (compare_round_segment_clearance(line, w, path, d, s).unwrap(), i as u32)
            }).min();
            if let Some((order @ (Less | Equal), i)) = best {
                let h = actual.next().unwrap();
                assert_eq!((h.target_index, h.piece_index, h.relation), (j as u32, i, order));
            }
        }
        assert!(actual.next().is_none());
    }
}

#[test]
fn arcs_do_not_use_their_missing_half_and_a_full_turn_can_be_concentric() {
    let path = [Circle(CircleTraversal { center: p(0, 0), start: p(5, 0), direction: Counterclockwise })];
    let arc = ClearanceSupport::Fragment(DirectedFragment::Arc {
        start: [9, -3], end: [9, 3], center: [9, 0], direction: Counterclockwise,
    });
    // 到左侧缺失半圆若按整圆只相距 1。真实最近距离是到两个端点的 √90−5。
    let targets = [
        target(arc, 2, 2), target(arc, 2, 3), target(ring(0, 0, 8), 2, 1),
        target(ring(0, 0, 5), 2, 0), target(ring(2, 0, 3), 1, 1),
    ];
    let hits = route_round_clearance_hits(&path, Loop, 2, &targets).unwrap();
    assert!(hits.iter().map(|h| (h.target_index, h.relation))
        .eq([(1, Less), (2, Equal), (3, Equal), (4, Less)]));
}

#[test]
fn pad_and_general_forms_preserve_the_same_original_occurrences() {
    let path = [Line([p(6, 0), p(4, 0)]), Line([p(4, 0), p(0, 0)])];
    let a = RoutePadTarget { center: p(0, 0), diameter_nm: 2, threshold_nm: 2 };
    let pads = [
        a, RoutePadTarget { diameter_nm: 0, ..a },
        RoutePadTarget { center: p(4, 2), threshold_nm: 0, ..a }, a,
    ];
    let targets = pads.map(|t| target(ClearanceSupport::Point(t.center), t.diameter_nm, t.threshold_nm));
    let left = route_pad_clearance_hits(&path, Travel, 2, &pads).unwrap();
    let right = route_round_clearance_hits(&path, Travel, 2, &targets).unwrap();
    assert!(left.iter().eq(right.iter()));
    assert!(right.iter().map(|h| (h.target_index, h.piece_index, h.relation)).eq([
        (0, 1, Less), (2, 0, Equal), (3, 1, Less),
    ]));
    let trace = [target(segment([0, -3], [0, 3]), 2, 2)];
    let hits = route_round_clearance_hits(&path, Travel, 2, &trace).unwrap();
    let first = hits.get(0).unwrap();
    assert_eq!((first.piece_index, first.relation), (1, Less));
}

#[test]
fn empty_inputs_still_validate_original_supports_and_cancellation() {
    let path = [Line([p(0, 0); 2])];
    let targets = [target(ring(2, 4, 2), 2, 1), target(ring(3, 4, 0), 0, 0)];
    for w in [0, 3] {
        assert!(route_round_clearance_hits(&path, Loop, w, &[]).unwrap().is_empty());
        let e = route_round_clearance_hits(&path, Loop, w, &targets).err().unwrap();
        assert_eq!((e.code, e.input_index), (ErrorCode::ContractMismatch, Some(1)));
        let state = CancellationState::new();
        state.request_cancel();
        let e = route_round_clearance_hits_with_cancel(&path, Loop, w, &[], state.token()).err().unwrap();
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    }
    assert!(route_round_clearance_hits(&path, Loop, 0, &targets[..1]).unwrap().is_empty());
}
