use core::cmp::Ordering::{Equal, Less};
use cosmos_api::{
    ClearanceFootKind::SegmentInterior, ClearanceParameter, ClearancePoint, ClearanceSupport, DirectedFragment,
    Point, RawPoint32, RoundClearanceTarget, segment_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn at(x: i32, numerator: u32) -> ClearancePoint {
    let map = segment_obstacle_map([p(x, 0), p(x + 1, 0)], &[]).unwrap();
    map.locate(ClearanceParameter::from_ratio(numerator, 2).unwrap()).unwrap().point()
}

fn target(support: ClearanceSupport, diameter_nm: u32, threshold_nm: u64) -> RoundClearanceTarget {
    RoundClearanceTarget { support, diameter_nm, threshold_nm }
}

#[test]
fn the_more_distant_wide_trace_and_repeated_origins_cannot_be_pruned() {
    let source = at(0, 1);
    let trace = |x| ClearanceSupport::Fragment(DirectedFragment::Segment { start: [x, -3], end: [x, 3] });
    // x=0.5，源半径 1.5。窄线净距 1.5，较远宽线净距 1。
    let narrow = target(trace(4), 1, 1);
    let wide = target(trace(6), 6, 1);
    let targets = [narrow, wide, target(trace(1), 0, 100), target(trace(6), 7, 1), wide];
    let hits = source.round_clearance_hits(3, &targets);
    assert!(hits.is_ok(), "异宽走线必须按材料净距检查全部来源");
    let hits = hits.unwrap();
    assert_eq!(hits.len(), 3);
    assert!(hits.iter().map(|(id, order, feet)| (id, order, feet.kind())).eq([
        (1, Equal, SegmentInterior), (3, Less, SegmentInterior), (4, Equal, SegmentInterior),
    ]));
    assert!(hits.get(3).is_none());
}

use cosmos_api::{
    ArcDirection::{Clockwise, Counterclockwise}, CancellationState, CircleTraversal,
    ClearanceFootKind::{BothEndpoints, Radial, WholeSupport}, ClearanceObstacle,
    ErrorCode, ErrorStage, circle_obstacle_map,
};

#[test]
fn the_closed_circle_can_leave_a_hole_touch_or_overlap_the_centered_disk() {
    let o = p(0, 0);
    let ring = ClearanceSupport::Circle { center: o, through: p(5, 0) };
    let targets = [7, 8, 9, 10, 11].map(|d| target(ring, d, 0));
    let source = at(0, 0);
    let hits = source.round_clearance_hits(2, &targets).unwrap();
    // 直径 7 时孔半径 1.5，8 时恰好与源盘外缘相切，10 时加宽到圆心。
    assert!(hits.iter().map(|(i, order, f)| (i, order, f.kind()))
        .eq((1..5).map(|i| (i, Equal, WholeSupport))));
    assert_eq!(hits.source_diameter_nm(), 2);
    assert!(core::ptr::eq(hits.targets(), &targets[..]));
    assert_eq!(hits.source().compare_nm([0, 0]).unwrap(), [Equal; 2]);
    let feet = hits.get(1).unwrap().2;
    drop(hits);
    assert_eq!(feet.finite_count(), None);
    assert_eq!(feet.compare_distance_nm(5).unwrap(), Equal);
}

#[test]
fn an_arc_gap_retains_both_caps_and_all_other_thresholds_stay_local() {
    let arc = ClearanceSupport::Fragment(DirectedFragment::Arc {
        center: [0, 0], start: [0, 3], end: [0, -3], direction: Clockwise,
    });
    let source = at(-1, 0);
    let targets = [target(arc, 2, 1), target(arc, 2, 2), target(arc, 0, u64::MAX)];
    let hits = source.round_clearance_hits(2, &targets).unwrap();
    assert_eq!(hits.len(), 1);
    let (id, order, feet) = hits.get(0).unwrap();
    assert_eq!((id, order, feet.kind(), feet.finite_count()), (1, Less, BothEndpoints, Some(2)));
}

#[test]
fn nested_radical_positions_match_individual_queries_at_every_original_index() {
    let path = CircleTraversal { center: p(5, 0), start: p(0, 0), direction: Counterclockwise };
    let ring = ClearanceSupport::Circle { center: p(0, 0), through: p(1, 1) };
    let map = circle_obstacle_map(path, &[ClearanceObstacle { support: ring, threshold_nm: 3 }]).unwrap();
    let t = map.get(1).unwrap().parameter();
    assert_ne!(t.parts().h, 0);
    let source = map.locate(t).unwrap().point();
    let seg = ClearanceSupport::Fragment(DirectedFragment::Segment { start: [-1, 1], end: [2, -1] });
    let targets = [
        target(ring, 1, 2), target(ring, 2, 2), target(ring, 2, 1),
        target(seg, 0, 1), target(seg, 1, 0), target(seg, u32::MAX, 0),
        target(ClearanceSupport::Point(p(-1_000_000_000, 0)), 1, u64::MAX),
    ];
    for d in [1, 2, u32::MAX] {
        let hits = source.round_clearance_hits(d, &targets).unwrap();
        if d == 1 {
            let (id, order, feet) = hits.get(0).unwrap();
            assert_eq!((id, order, feet.kind()), (0, Equal, Radial));
        }
        let mut actual = hits.iter();
        for (i, t) in targets.iter().enumerate() {
            let f = source.nearest_on(t.support).unwrap();
            let order = f.compare_round_clearance_nm(d, t.diameter_nm, t.threshold_nm).unwrap();
            if let Some(expected @ (Less | Equal)) = order {
                let (id, value, bound) = actual.next().unwrap();
                assert_eq!((id as usize, value, bound.kind()), (i, expected, f.kind()));
                assert_eq!(bound.compare_round_clearance_nm(d, t.diameter_nm, t.threshold_nm).unwrap(), order);
            }
        }
        assert!(actual.next().is_none());
    }
}

#[test]
fn empty_materials_do_not_hide_bad_inputs_and_empty_results_are_cancellable() {
    let source = at(0, 0);
    let good = target(ClearanceSupport::Point(p(10, 0)), 1, 1);
    let empty = target(good.support, 0, 80);
    let bad = target(ClearanceSupport::Circle { center: p(3, 0), through: p(3, 0) }, 0, 0);
    for d in [0, 1] {
        for inputs in [&[][..], &[empty], &[good, empty]] {
            let hits = source.round_clearance_hits(d, inputs).unwrap();
            assert!(hits.is_empty() && hits.get(0).is_none() && hits.iter().len() == 0);
        }
        let inputs = [good, empty, bad];
        let err = source.round_clearance_hits(d, &inputs).err().unwrap();
        assert_eq!((err.code, err.input_index), (ErrorCode::ContractMismatch, Some(2)));
        let state = CancellationState::new();
        state.request_cancel();
        let e = source.round_clearance_hits_with_cancel(d, &[], state.token()).err().unwrap();
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    }
}
