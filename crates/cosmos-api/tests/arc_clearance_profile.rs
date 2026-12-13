use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    ArcDirection::{Clockwise, Counterclockwise},
    DirectedFragment::{Arc, Segment},
    arc_clearance_profile as profile,
};

#[test]
fn tangent_on_a_chart_seam_occurs_once() {
    let source = Arc { start: [1, 0], end: [-1, 0], center: [0, 0], direction: Counterclockwise };
    let target = Segment { start: [-2, 2], end: [2, 2] };
    let result = profile(source, target, 1).unwrap();
    let knots = result.knots();
    assert_eq!(knots.len(), 3);
    assert_eq!(knots[0].after(), Some(Greater));
    assert_eq!((knots[1].at(), knots[1].after()), (Equal, Some(Greater)));
    assert_eq!(knots[1].parameter().chart_index(), 0);
    assert_eq!(knots[1].parameter().compare_ratio(1, 1).unwrap(), Equal);
    assert_eq!((knots[2].at(), knots[2].after()), (Greater, None));
}

#[test]
fn negative_lead_double_root_and_linear_drop_keep_isolated_points() {
    let source = Arc { start: [5, 0], end: [0, 5], center: [0, 0], direction: Counterclockwise };
    // 在 (3,4) 处到 3x+4y=0 的距离达到最大值 5。对应上界为负首项重根。
    let tangent = Segment { start: [-8, 6], end: [8, -6] };
    // 同一点落在 y=(x+5)/2 上。延拓到 (−5,0) 仍在线上，所以首项为零。
    let through = Segment { start: [-5, 0], end: [5, 5] };
    let mut previous = None;
    for (target, s, side) in [(tangent, 5, Less), (through, 0, Greater)] {
        let result = profile(source, target, s).unwrap();
        let knots = result.knots();
        assert_eq!(knots.len(), 3);
        assert_eq!((knots[0].at(), knots[0].after()), (side, Some(side)));
        assert_eq!((knots[1].at(), knots[1].after()), (Equal, Some(side)));
        assert_eq!((knots[2].at(), knots[2].after()), (side, None));
        let t = knots[1].parameter();
        assert_eq!(t.compare_ratio(1, 2).unwrap(), Equal);
        if let Some(other) = previous {
            assert_eq!(t.compare(other).unwrap(), Equal);
            assert_eq!(t.parts().branch, 0);
        } else {
            assert_ne!(t.parts().branch, 0);
        }
        previous = Some(t);
    }
}

#[test]
fn major_arc_reversed_overlap_removes_seams_and_stops_at_exact_tail() {
    let source = Arc { start: [5, 0], end: [3, 4], center: [0, 0], direction: Clockwise };
    let target = Arc { start: [3, 4], end: [5, 0], center: [0, 0], direction: Counterclockwise };
    let result = profile(source, target, 0).unwrap();
    assert!(matches!(result.source(), Arc { direction: Clockwise, .. }));
    assert!(matches!(result.target(), Arc { direction: Counterclockwise, .. }));
    assert_eq!(result.threshold_nm(), 0);
    let knots = result.knots();
    assert_eq!(knots.len(), 2);
    assert_eq!((knots[0].at(), knots[0].after()), (Equal, Some(Equal)));
    assert_eq!((knots[1].at(), knots[1].after()), (Equal, None));
    let (a, b) = (knots[0].parameter(), knots[1].parameter());
    assert_eq!(a.compare_ratio(0, 1).unwrap(), Equal);
    assert_eq!(a.compare(b).unwrap(), Less);
    assert_eq!(b.chart_index(), 3);
    assert_eq!(b.compare_ratio(1, 3).unwrap(), Equal);

    let short = Arc { start: [5, 0], end: [3, 4], center: [0, 0], direction: Counterclockwise };
    let result = profile(short, target, 0).unwrap();
    let knots = result.knots();
    assert_eq!(knots.len(), 2);
    assert_eq!((knots[0].at(), knots[0].after()), (Equal, Some(Greater)));
    assert_eq!(knots[1].at(), Equal);
    assert_eq!(knots[1].parameter().compare_ratio(1, 2).unwrap(), Equal);
}

#[test]
fn half_circle_overlap_subinterval_is_not_extended_by_the_opposite_ray() {
    let path = Arc { start: [5, 0], end: [-5, 0], center: [0, 0], direction: Counterclockwise };
    let target = Arc { start: [-3, 4], end: [3, 4], center: [0, 0], direction: Clockwise };
    let result = profile(path, target, 0).unwrap();
    let knots = result.knots();
    assert_eq!(knots.len(), 4);
    assert_eq!((knots[0].at(), knots[0].after()), (Greater, Some(Greater)));
    assert_eq!((knots[1].at(), knots[1].after()), (Equal, Some(Equal)));
    assert_eq!((knots[2].at(), knots[2].after()), (Equal, Some(Greater)));
    assert_eq!(knots[3].at(), Greater);
    assert_eq!(knots[1].parameter().compare_ratio(1, 2).unwrap(), Equal);
    assert_eq!(knots[2].parameter().chart_index(), 1);
    assert_eq!(knots[2].parameter().compare_ratio(1, 3).unwrap(), Equal);
}

#[test]
fn target_center_is_an_equality_only_at_the_radius() {
    let path = Arc { start: [1, -1], end: [1, 1], center: [1, 0], direction: Clockwise };
    let target = Arc { start: [0, -5], end: [0, 5], center: [0, 0], direction: Counterclockwise };
    let result = profile(path, target, 5).unwrap();
    let knots = result.knots();
    assert_eq!(knots.len(), 3);
    assert_eq!(knots[0].after(), Some(Less));
    assert_eq!((knots[1].at(), knots[1].after()), (Equal, Some(Less)));
    let result = profile(path, target, 6).unwrap();
    assert_eq!(result.knots().len(), 2);
    assert_eq!(result.knots()[0].after(), Some(Less));
}

#[test]
fn nested_radicals_order_both_annular_crossings_with_dependent_bases() {
    let solve = |k: i32| {
        let path = Arc {
            start: [5*k, 0], end: [0, 5*k], center: [0, 0], direction: Counterclockwise,
        };
        let target = Arc {
            start: [6*k, k], end: [4*k, -k], center: [5*k, 0], direction: Counterclockwise,
        };
        profile(path, target, k as u32).unwrap()
    };
    // 到弧心的距离为 10kt/√(1+t²)。穿越内外界时分别等于 k(√2∓1)。
    let result = solve(1);
    let knots = result.knots();
    assert_eq!(knots.len(), 4);
    assert_eq!(knots[0].after(), Some(Greater));
    assert_eq!((knots[1].at(), knots[1].after()), (Equal, Some(Less)));
    assert_eq!((knots[2].at(), knots[2].after()), (Equal, Some(Greater)));
    let (a, b) = (knots[1].parameter(), knots[2].parameter());
    assert_eq!(a.compare_ratio(41, 1000).unwrap(), Greater);
    assert_eq!(a.compare_ratio(42, 1000).unwrap(), Less);
    assert_eq!(b.compare_ratio(248, 1000).unwrap(), Greater);
    assert_eq!(b.compare_ratio(249, 1000).unwrap(), Less);
    let other = solve(100_000_000);
    let (c, d) = (other.knots()[1].parameter(), other.knots()[2].parameter());
    assert_ne!(a.parts().r, c.parts().r);
    assert_eq!(a.compare(c).unwrap(), Equal);
    assert_eq!(b.compare(d).unwrap(), Equal);
    assert_eq!(b.compare(c).unwrap(), Greater);
}

#[test]
fn tiny_terminal_angle_and_full_width_unsigned_ratio() {
    use cosmos_api::ErrorCode;
    let m = 1_000_000_000;
    let path = Arc {
        start: [m, m - 1], end: [m - 1, m], center: [-m, -m], direction: Counterclockwise,
    };
    let result = profile(path, path, 0).unwrap();
    let knots = result.knots();
    assert_eq!(knots.len(), 2);
    assert_eq!(knots[0].after(), Some(Equal));
    let t = knots[1].parameter();
    let n = 3_999_999_999u64;
    assert_eq!(t.compare_ratio(n, n*n).unwrap(), Equal);
    assert_eq!(t.compare_ratio(1, n).unwrap(), Equal);
    assert_eq!(t.compare_ratio(1, n+1).unwrap(), Greater);
    assert_eq!(t.compare_ratio(u64::MAX, u64::MAX).unwrap(), Less);
    assert_eq!(t.compare_ratio(1, 0).unwrap_err().code, ErrorCode::ContractMismatch);
}

#[test]
fn major_arc_leaves_the_input_window_even_above_segment_cutoff() {
    let m = 1_000_000_000;
    let path = Arc {
        start: [m, m], end: [m, -m], center: [-m, 0], direction: Counterclockwise,
    };
    let target = Segment { start: [m, -1], end: [m, 1] };
    // 两端距目标小于 1 m，中间最左点距目标 2+√5 m。
    let result = profile(path, target, 3_000_000_000).unwrap();
    let knots = result.knots();
    assert_eq!(knots.len(), 4);
    assert_eq!((knots[0].at(), knots[0].after()), (Less, Some(Less)));
    assert_eq!((knots[1].at(), knots[1].after()), (Equal, Some(Greater)));
    assert_eq!((knots[2].at(), knots[2].after()), (Equal, Some(Less)));
    assert_eq!(knots[3].at(), Less);
    let result = profile(path, target, u32::MAX).unwrap();
    assert_eq!(result.knots().len(), 2);
    assert_eq!(result.knots()[0].after(), Some(Less));
}

#[test]
fn cancellation_and_invalid_inputs_precede_distance_work() {
    use cosmos_api::{CancellationState, ErrorCode, ErrorStage, arc_clearance_profile_with_cancel};
    let path = Arc { start: [1, 0], end: [0, 1], center: [0, 0], direction: Counterclockwise };
    let line = Segment { start: [1, 0], end: [0, 1] };
    let closed = Arc { start: [1, 0], end: [1, 0], center: [0, 0], direction: Clockwise };
    let invalid = Arc { start: [1, 0], end: [0, 2], center: [0, 0], direction: Clockwise };
    let outside = Segment { start: [i32::MAX, 0], end: [0, 0] };
    for (source, target, code) in [
        (line, path, ErrorCode::ContractMismatch), (closed, path, ErrorCode::ContractMismatch),
        (invalid, line, ErrorCode::ContractMismatch), (path, invalid, ErrorCode::ContractMismatch),
        (path, outside, ErrorCode::CoordinateOutOfRange),
    ] {
        let err = profile(source, target, u32::MAX).err().unwrap();
        assert_eq!((err.code, err.stage), (code, Some(ErrorStage::InputValidation)));
    }
    let cancel = CancellationState::new();
    cancel.request_cancel();
    let err = arc_clearance_profile_with_cancel(line, closed, 0, cancel.token()).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}

#[test]
fn strict_constant_profiles_keep_the_unreduced_terminal_chart_of_a_major_arc() {
    use cosmos_api::{ClearanceTarget, arc_clearance_map};
    let source = Arc { start: [5, 0], end: [3, 4], center: [0, 0], direction: Clockwise };
    let far = Arc { start: [11, 11], end: [9, 9], center: [10, 10], direction: Counterclockwise };
    let near = Segment { start: [0, 0], end: [1, 0] };
    let cases = [(far, 4, Greater), (near, 8, Less)];
    for (target, threshold, expected) in cases {
        let one = profile(source, target, threshold).unwrap();
        assert_eq!(one.knots().len(), 2);
        let (a, b) = (one.knots()[0], one.knots()[1]);
        assert_eq!((a.at(), a.after(), b.at(), b.after()), (expected, Some(expected), expected, None));
        // 末图由 (0,5) 顺时针到 (3,4)，尾参量为 15/45。
        let tail = b.parameter();
        let parts = tail.parts();
        assert_eq!((tail.chart_index(), parts.a, parts.b, parts.c), (3, 0, 45, -30));
    }
    let targets = cases.map(|(fragment, threshold_nm, _)| ClearanceTarget { fragment, threshold_nm });
    let map = arc_clearance_map(source, &targets).unwrap();
    assert_eq!(map.len(), 2);
    let last = map.get(1).unwrap();
    let end = last.parameter();
    assert_eq!((end.chart_index(), end.parts().b, end.parts().c), (3, 45, -30));
    assert_eq!(last.changes().map(|item| item.at).collect::<Vec<_>>(), [Greater, Less]);
}
