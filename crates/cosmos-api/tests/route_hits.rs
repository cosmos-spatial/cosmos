use core::cmp::Ordering::{Equal, Less};
use cosmos_api::{
    ClearanceObstacle, ClearanceSupport, Point, RawPoint32, RouteClearanceHit,
    RouteDomain::{Loop, Travel}, RoutePiece::{self, Line}, route_clearance_hits,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }
fn target(x: i32, y: i32, threshold_nm: u32) -> ClearanceObstacle {
    ClearanceObstacle { support: ClearanceSupport::Point(p(x, y)), threshold_nm }
}

#[test]
fn an_earlier_equality_cannot_hide_a_later_strict_violation() {
    let path = [Line([p(4, 0), p(2, 0)]), Line([p(2, 0), p(0, 0)])];
    let targets = [target(0, 0, 2), target(2, 0, 0)];
    let result = route_clearance_hits(&path, Travel, &targets);
    assert!(result.is_ok(), "应交付整条路径的阈值命中");
    let result = result.unwrap();
    assert_eq!(result.iter().collect::<Vec<_>>(), [
        RouteClearanceHit { target_index: 0, piece_index: 1, relation: Less },
        RouteClearanceHit { target_index: 1, piece_index: 0, relation: Equal },
    ]);
}

use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, CircleTraversal, DirectedFragment, ErrorCode,
    ErrorStage, RouteDomain, RoutePiece::{Arc, Circle}, route_clearance_hits_with_cancel, route_clearance_profile,
};

fn compare_directly(path: &[RoutePiece], domain: RouteDomain, targets: &[ClearanceObstacle]) {
    let batch = route_clearance_hits(path, domain, targets).unwrap();
    let mut expected = Vec::new();
    for (j, &obstacle) in targets.iter().enumerate() {
        let full = route_clearance_profile(path, domain, obstacle).unwrap();
        // 接头的点值属于两侧，开区间只属于实际出发片。
        let mut values = Vec::new();
        for k in full.iter() {
            values.push((k.at(), k.position().piece));
            if let Some(arrival) = k.incoming() { values.push((k.at(), arrival.piece)); }
            if let Some(v) = k.after() { values.push((v, k.position().piece)); }
        }
        let (relation, piece_index) = values.into_iter().min().unwrap();
        if relation <= Equal {
            expected.push(RouteClearanceHit { target_index: j as u32, piece_index, relation });
        }
    }
    assert_eq!(batch.iter().collect::<Vec<_>>(), expected);
    assert!(batch.get(batch.len()).is_none() && batch.get(usize::MAX).is_none());
    assert_eq!(batch.domain(), domain);
    assert!(core::ptr::eq(batch.pieces(), path) && core::ptr::eq(batch.targets(), targets));
    let cost = batch.cost();
    assert_eq!(cost.borrowed_bytes, (core::mem::size_of_val(path) + core::mem::size_of_val(targets)) as u64);
    assert!(cost.peak_controlled_bytes >= cost.borrowed_bytes + cost.result_allocation_bytes);
}

#[test]
fn mixed_paths_against_each_original_profile_in_both_domains() {
    let arc = DirectedFragment::Arc {
        start: [5, 0], end: [3, 4], center: [0, 0], direction: Counterclockwise,
    };
    let path = [
        Arc(arc), Line([p(3, 4); 2]), Line([p(3, 4), p(-5, 0)]),
        Circle(CircleTraversal { start: p(-5, 0), center: p(0, 0), direction: Counterclockwise }),
        Line([p(-5, 0), p(5, 0)]),
    ];
    let mut targets = Vec::new();
    for support in [
        ClearanceSupport::Fragment(arc),
        ClearanceSupport::Fragment(DirectedFragment::Segment { start: [5, -4], end: [5, 7] }),
        ClearanceSupport::Circle { center: p(1, -2), through: p(4, -1) },
        ClearanceSupport::Circle { center: p(0, 0), through: p(3, 4) },
        ClearanceSupport::Point(p(4, 3)), ClearanceSupport::Point(p(3, 4)),
        ClearanceSupport::Point(p(-3, -4)), ClearanceSupport::Point(p(0, 0)),
        ClearanceSupport::Point(p(5, 0)), ClearanceSupport::Point(p(30, 80)),
    ] {
        for threshold_nm in [0, 1, 5, u32::MAX] {
            targets.push(ClearanceObstacle { support, threshold_nm });
        }
    }
    for domain in [Loop, Travel] { compare_directly(&path, domain, &targets); }
}

#[test]
fn zero_width_boxes_keep_contacts_and_reject_corner_false_positives() {
    let path = [Line([p(0, 0); 2]); 3];
    let targets = [
        target(1, 1, 1), target(0, 0, 0), target(0, 1, 1), target(1, 0, 1),
        target(0, 0, 0), target(3, 4, 5), target(0, 2, 1), target(0, 0, 1),
    ];
    let hits = route_clearance_hits(&path, Loop, &targets).unwrap();
    assert_eq!(hits.candidate_pairs(), 21);
    assert_eq!(hits.iter().map(|h| (h.target_index, h.piece_index, h.relation)).collect::<Vec<_>>(),
        [(1, 0, Equal), (2, 0, Equal), (3, 0, Equal), (4, 0, Equal), (5, 0, Equal), (7, 0, Less)]);
}

#[test]
fn a_later_sweep_event_can_supply_the_earlier_piece() {
    let path = [Line([p(8, 0), p(6, 0)]), Line([p(6, 0), p(-3, 0)])];
    let targets = [target(0, 0, 10), target(0, 0, 6), target(6, 0, 0)];
    let hits = route_clearance_hits(&path, Travel, &targets).unwrap();
    assert_eq!(hits.iter().map(|h| (h.piece_index, h.relation)).collect::<Vec<_>>(),
        [(0, Less), (1, Less), (0, Equal)]);
}

#[test]
fn contacts_between_knots_and_violations_only_on_an_open_interval_are_distinct() {
    let path = [Line([p(-4, 0), p(4, 0)])];
    let targets = [target(0, 2, 2), target(0, 2, 3), target(0, 2, 1)];
    let hits = route_clearance_hits(&path, Travel, &targets).unwrap();
    assert_eq!(hits.iter().map(|h| h.relation).collect::<Vec<_>>(), [Equal, Less]);
}

#[test]
fn both_intersections_outside_the_input_window_still_count() {
    let m = 1_000_000_000;
    // 两圆半径均为 1.5m，交点纵坐标为 ±√35 m/4，均超出输入坐标窗。
    let path = [Circle(CircleTraversal {
        start: p(-m / 2, 0), center: p(m, 0), direction: Counterclockwise,
    })];
    let circle = ClearanceSupport::Circle { center: p(m / 2, 0), through: p(-m, 0) };
    let targets = [
        ClearanceObstacle { support: circle, threshold_nm: 0 },
        target(m, 0, 1_499_999_999), target(m, 0, 1_500_000_000), target(m, 0, u32::MAX),
    ];
    let result = route_clearance_hits(&path, Loop, &targets).unwrap();
    assert_eq!(result.iter().map(|h| (h.target_index, h.relation)).collect::<Vec<_>>(),
        [(0, Equal), (2, Equal), (3, Less)]);
}

#[test]
fn empty_or_invalid_input_and_pre_cancel_do_not_publish_a_prefix() {
    let a = p(0, 0);
    let line = Line([a, p(1, 0)]);
    let empty = route_clearance_hits(&[line], Travel, &[]).unwrap().is_empty();
    assert!(empty);
    let distant = [target(0, 5, 1)];
    let path = [line];
    let none = route_clearance_hits(&path, Travel, &distant).unwrap();
    assert!(none.is_empty() && none.candidate_pairs() == 0);
    let bad = ClearanceObstacle { support: ClearanceSupport::Circle { center: a, through: a }, ..distant[0] };
    for (pieces, targets, index) in [
        (&[][..], &[][..], None),
        (&[line, line], &[], Some(1)),
        (&[line], &[target(0, 0, 0), distant[0], bad], Some(2)),
    ] {
        let e = route_clearance_hits(pieces, Travel, targets).err().unwrap();
        assert_eq!((e.code, e.stage, e.input_index),
            (ErrorCode::ContractMismatch, Some(ErrorStage::InputValidation), index));
    }
    let token = CancellationState::new();
    token.request_cancel();
    let e = route_clearance_hits_with_cancel(&path, Travel, &distant, token.token()).err().unwrap();
    assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}

#[test]
fn sparse_batch_has_only_one_candidate_per_target() {
    let path: Vec<_> = (0..512).map(|i| Line([p(4*i, 0), p(4*i+4, 0)])).collect();
    let targets: Vec<_> = (0..512).rev().map(|i| target(4*i+2, 0, 0)).collect();
    let result = route_clearance_hits(&path, Travel, &targets).unwrap();
    assert_eq!(result.candidate_pairs(), 512);
    assert_eq!(result.len(), 512);
    for (i, hit) in result.iter().enumerate() {
        assert_eq!((hit.target_index, hit.piece_index, hit.relation), (i as u32, 511 - i as u32, Equal));
    }
}
