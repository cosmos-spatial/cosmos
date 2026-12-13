use core::cmp::Ordering::{Equal, Less};
use cosmos_api::{
    Point, RawPoint32, RouteClearanceHit, RouteDomain::Travel, RoutePadTarget,
    RoutePiece::Line, route_pad_clearance_hits,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn pad(x: i32, y: i32, diameter_nm: u32, threshold_nm: u64) -> RoutePadTarget {
    RoutePadTarget { center: p(x, y), diameter_nm, threshold_nm }
}

#[test]
fn outward_boxes_do_not_quantize_half_radii_or_change_original_indices() {
    let pieces = [Line([p(-3, 0), p(3, 0)])];
    // 同一圆心，中心距 4。净距分别为 1.5、空、1、0.5 nm。
    let targets = [pad(0, 4, 2, 1), pad(0, 4, 0, 10), pad(0, 4, 3, 1), pad(0, 4, 4, 1)];
    let result = route_pad_clearance_hits(&pieces, Travel, 3, &targets);
    assert!(result.is_ok(), "须按原始直径检查所有圆焊盘");
    let hits = result.unwrap();
    assert_eq!(hits.candidate_pairs(), 3);
    assert!(hits.iter().eq([
        RouteClearanceHit { target_index: 2, piece_index: 0, relation: Equal },
        RouteClearanceHit { target_index: 3, piece_index: 0, relation: Less },
    ]));
    assert!(hits.get(2).is_none());
    assert!(core::ptr::eq(hits.targets(), &targets[..]));
    assert!(core::ptr::eq(hits.pieces(), &pieces[..]));
    assert_eq!(hits.width_nm(), 3);
}

use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, CircleTraversal, ClearanceParameter,
    ClearanceSupport, DirectedFragment, ErrorCode, ErrorStage, RouteDomain::Loop,
    RoutePiece::{Arc, Circle}, compare_round_segment_clearance,
    route_pad_clearance_hits_with_cancel, segment_obstacle_map,
};

#[test]
fn contact_at_a_joint_and_later_strict_violations_choose_the_correct_piece() {
    let a = p(6, 0);
    let b = p(4, 0);
    let c = p(0, 0);
    let pieces = [Line([a, b]), Line([b, b]), Line([b, c]), Line([c, a])];
    let targets = [
        pad(0, 0, 2, 2), pad(4, 2, 2, 0), pad(0, 0, 2, 0), pad(0, 0, 2, 2),
    ];
    let hits = route_pad_clearance_hits(&pieces, Loop, 2, &targets).unwrap();
    assert!(hits.iter().map(|h| (h.target_index, h.piece_index, h.relation)).eq([
        (0, 2, Less), (1, 0, Equal), (2, 2, Equal), (3, 2, Less),
    ]));
    // 直段用两条圆端段的精确整数判定独立对照，含折返、停驻和零材料。
    for w in [0, 1, 2, 5, u32::MAX] {
        let batch = route_pad_clearance_hits(&pieces, Loop, w, &targets).unwrap();
        let mut it = batch.iter();
        for (i, t) in targets.iter().enumerate() {
            let best = [[a, b], [b, b], [b, c], [c, a]].into_iter().enumerate()
                .filter_map(|(j, path)| {
                    compare_round_segment_clearance(path, w, [t.center; 2], t.diameter_nm, t.threshold_nm as u32)
                        .map(|value| (value, j as u32))
                }).min();
            if let Some((relation @ (Less | Equal), piece_index)) = best {
                assert_eq!(it.next(), Some(RouteClearanceHit { target_index: i as u32, piece_index, relation }));
            }
        }
        assert!(it.next().is_none());
    }
}

#[test]
fn the_existing_hits_type_can_still_read_targets_by_qualified_name() {
    use cosmos_api::{ClearanceObstacle, RouteClearanceHits, route_clearance_hits};
    let path = [Line([p(0, 0), p(1, 0)])];
    let original = [ClearanceObstacle { support: ClearanceSupport::Point(p(0, 0)), threshold_nm: 0 }];
    let legacy: RouteClearanceHits<'_> = route_clearance_hits(&path, Travel, &original).unwrap();
    assert!(core::ptr::eq(RouteClearanceHits::targets(&legacy), &original[..]));
}

#[test]
fn a_full_turn_keeps_its_hole_and_the_extreme_radius_needs_no_input_window_clip() {
    let m = 1_000_000_000;
    let pieces = [Circle(CircleTraversal {
        center: p(m, 0), start: p(-m / 2, 0), direction: Counterclockwise,
    })];
    let targets = [
        pad(m, 0, 2, 1_499_999_997), pad(m, 0, 2, 1_499_999_998),
        pad(m, 0, 2, u64::MAX), pad(-m / 2, 0, 1, 0), pad(m, 0, u32::MAX, 0),
    ];
    let hits = route_pad_clearance_hits(&pieces, Loop, 2, &targets).unwrap();
    assert!(hits.iter().map(|h| (h.target_index, h.relation)).eq([
        (1, Equal), (2, Less), (3, Equal), (4, Equal),
    ]));
    // 直径和下限使 H 超过 u64，建盒仍须覆盖相距 √8×10⁹ 的两个 P0 极点。
    let stationary = [Line([p(m, m); 2])];
    let far = [pad(-m, -m, u32::MAX, u64::MAX)];
    assert_eq!(route_pad_clearance_hits(&stationary, Loop, u32::MAX, &far).unwrap()
        .get(0).unwrap().relation, Less);
}

#[test]
fn mixed_pieces_match_disk_queries_for_arc_caps_radial_feet_and_stationary_sources() {
    let arc = DirectedFragment::Arc {
        start: [0, -3], end: [0, 3], center: [0, 0], direction: Counterclockwise,
    };
    let circle = CircleTraversal { center: p(-4, 3), start: p(0, 3), direction: Counterclockwise };
    let path = [Arc(arc), Circle(circle), Line([circle.start; 2])];
    let supports = [
        ClearanceSupport::Fragment(arc),
        ClearanceSupport::Circle { center: circle.center, through: circle.start },
        ClearanceSupport::Point(circle.start),
    ];
    let targets = [
        pad(-1, 0, 2, 2), pad(6, 0, 1, 1), pad(0, 0, 2, 1), pad(-4, 3, 1, 3),
        pad(8, -6, 2, 5), pad(0, 0, 0, u64::MAX), pad(-4, 10, 3, 0),
    ];
    let hits = route_pad_clearance_hits(&path, Travel, 2, &targets).unwrap();
    let mut actual = hits.iter();
    for (j, target) in targets.iter().enumerate() {
        let map = segment_obstacle_map([target.center; 2], &[]).unwrap();
        let center = map.locate(ClearanceParameter::from_ratio(0, 1).unwrap()).unwrap().point();
        let best = supports.iter().enumerate().filter_map(|(i, &support)| {
            center.nearest_on(support).unwrap().compare_round_clearance_nm(
                target.diameter_nm, 2, target.threshold_nm,
            ).unwrap().map(|order| (order, i as u32))
        }).min();
        if let Some((relation @ (Less | Equal), piece_index)) = best {
            assert_eq!(actual.next(), Some(RouteClearanceHit { target_index: j as u32, piece_index, relation }));
        }
    }
    assert!(actual.next().is_none());
}

#[test]
fn sparse_reverse_order_preserves_original_pad_ids() {
    let path: Vec<_> = (0..512).map(|x| Line([p(8*x, 0), p(8*x+8, 0)])).collect();
    let pads: Vec<_> = (0..512).rev().map(|x| pad(8*x+4, 1, 1, 0)).collect();
    let hits = route_pad_clearance_hits(&path, Travel, 1, &pads).unwrap();
    assert_eq!((hits.candidate_pairs(), hits.len()), (512, 512));
    for (i, h) in hits.iter().enumerate() {
        assert_eq!((h.target_index, h.piece_index, h.relation), (i as u32, 511-i as u32, Equal));
    }
}

#[test]
fn empty_materials_still_require_valid_routes_and_observe_cancellation() {
    let line = Line([p(0, 0), p(1, 0)]);
    let pads = [pad(0, 0, 0, u64::MAX)];
    for w in [0, 2] {
        assert!(route_pad_clearance_hits(&[line], Travel, w, &pads).unwrap().is_empty());
        assert!(route_pad_clearance_hits(&[line], Travel, w, &[]).unwrap().is_empty());
        for (pieces, domain, index) in [
            (&[][..], Travel, None), (&[line, line], Travel, Some(1)), (&[line], Loop, Some(0)),
        ] {
            let e = route_pad_clearance_hits(pieces, domain, w, &pads).err().unwrap();
            assert_eq!((e.code, e.input_index), (ErrorCode::ContractMismatch, index));
        }
        let state = CancellationState::new();
        state.request_cancel();
        let e = route_pad_clearance_hits_with_cancel(&[line], Travel, w, &pads, state.token()).err().unwrap();
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    }
}
