use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    ArcDirection::{Clockwise, Counterclockwise},
    DirectedFragment::{Arc, Segment},
    Point, RawPoint32, segment_clearance_profile as profile,
};

fn point(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

#[test]
fn quartic_exit_and_isolated_endpoint_survive_feature_switches() {
    let path = [point(0, 1), point(4, 1)];
    let arc = Arc { start: [1, -1], end: [1, 1], center: [0, 0], direction: Counterclockwise };
    let result = profile(path, arc, 1).unwrap();
    let knots = result.knots();
    assert_eq!(knots.len(), 3);
    assert_eq!(knots[0].parameter().compare_ratio(0, 1).unwrap(), Equal);
    assert_eq!((knots[0].at(), knots[0].after()), (Equal, Some(Less)));
    assert_eq!((knots[1].at(), knots[1].after()), (Equal, Some(Greater)));
    assert_eq!((knots[2].at(), knots[2].after()), (Greater, None));
    assert_eq!(knots[2].parameter().compare_ratio(1, 1).unwrap(), Equal);
    // 横坐标为 √(2+2√2)。归一参数严格落在 549/1000 与 550/1000 之间。
    let t = knots[1].parameter();
    assert_eq!(t.compare_ratio(549, 1000).unwrap(), Greater);
    assert_eq!(t.compare_ratio(550, 1000).unwrap(), Less);

    let reversed = Arc { start: [1, 1], end: [1, -1], center: [0, 0], direction: Clockwise };
    let again = profile(path, reversed, 1).unwrap();
    assert_eq!(t.compare(again.knots()[1].parameter()).unwrap(), Equal);
}

#[test]
fn parallel_support_has_a_whole_closed_equality_interval() {
    let path = [point(0, 0), point(4, 0)];
    let segment = Segment { start: [0, 2], end: [4, 2] };
    let result = profile(path, segment, 2).unwrap();
    let knots = result.knots();
    assert_eq!(knots.len(), 2);
    assert_eq!((knots[0].at(), knots[0].after()), (Equal, Some(Equal)));
    assert_eq!((knots[1].at(), knots[1].after()), (Equal, None));
}

#[test]
fn zero_threshold_keeps_both_overlap_and_contact() {
    let path = [point(-3, 0), point(3, 0)];
    let overlap = profile(path, Segment { start: [1, 0], end: [-1, 0] }, 0).unwrap();
    let knots = overlap.knots();
    assert_eq!(knots.len(), 4);
    assert_eq!(knots[1].parameter().compare_ratio(1, 3).unwrap(), Equal);
    assert_eq!(knots[2].parameter().compare_ratio(2, 3).unwrap(), Equal);
    assert_eq!((knots[1].at(), knots[1].after()), (Equal, Some(Equal)));
    assert_eq!((knots[2].at(), knots[2].after()), (Equal, Some(Greater)));

    let tangent = Arc { start: [2, 2], end: [-2, 2], center: [0, 2], direction: Clockwise };
    let result = profile(path, tangent, 0).unwrap();
    let knots = result.knots();
    assert_eq!(knots.len(), 3);
    assert_eq!(knots[1].parameter().compare_ratio(1, 2).unwrap(), Equal);
    assert_eq!(knots[0].after(), Some(Greater));
    assert_eq!((knots[1].at(), knots[1].after()), (Equal, Some(Greater)));
}

#[test]
fn major_arc_and_stationary_path_respect_the_center() {
    let path = [point(-5, 0); 2];
    let major = Arc { start: [3, -4], end: [3, 4], center: [0, 0], direction: Clockwise };
    let minor = Arc { start: [3, -4], end: [3, 4], center: [0, 0], direction: Counterclockwise };
    assert_eq!(profile(path, major, 0).unwrap().knots()[0].after(), Some(Equal));
    assert_eq!(profile(path, minor, 0).unwrap().knots()[0].after(), Some(Greater));
    // 两个起点各自只通过一道方向约束，终点落在被排除的短弧上。
    // 弦内部严格在圆内，零阈值只在起点命中。
    for y in [-5, 5] {
        let result = profile([point(0, y), point(5, 0)], major, 0).unwrap();
        let knots = result.knots();
        assert_eq!(knots.len(), 2);
        assert_eq!((knots[0].at(), knots[0].after()), (Equal, Some(Greater)));
        assert_eq!((knots[1].at(), knots[1].after()), (Greater, None));
    }
    for (s, expected) in [(4, Greater), (5, Equal), (6, Less)] {
        let result = profile([point(0, 0); 2], major, s).unwrap();
        let knots = result.knots();
        assert_eq!(knots.len(), 2);
        assert_eq!((knots[0].at(), knots[0].after()), (expected, Some(expected)));
        assert_eq!(knots[1].at(), expected);
    }
}

#[test]
fn entry_cancellation_precedes_validation_and_validation_precedes_large_threshold() {
    use cosmos_api::{CancellationState, ErrorCode, ErrorStage, segment_clearance_profile_with_cancel};
    let path = [point(0, 0), point(1, 0)];
    for (target, code) in [
        (Segment { start: [4, 0], end: [4, 0] }, ErrorCode::ContractMismatch),
        (Arc { start: [1, 0], end: [0, 2], center: [0, 0], direction: Clockwise },
            ErrorCode::ContractMismatch),
        (Segment { start: [0, 0], end: [i32::MAX, 0] }, ErrorCode::CoordinateOutOfRange),
    ] {
        let error = profile(path, target, u32::MAX).err().unwrap();
        assert_eq!(error.code, code);
        assert_eq!(error.stage, Some(ErrorStage::InputValidation));
    }
    let target = Segment { start: [1, 1], end: [1, 1] };
    let cancel = CancellationState::new();
    cancel.request_cancel();
    let error = segment_clearance_profile_with_cancel(path, target, 1, cancel.token()).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert_eq!(error.stage, Some(ErrorStage::InputValidation));
}

#[test]
fn different_radicals_order_by_value_even_when_sources_change() {
    let exit = |k| {
        let arc = Arc { start: [k, -k], end: [k, k], center: [0, 0], direction: Counterclockwise };
        let result = profile([point(0, k), point(4 * k, k)], arc, k as u32).unwrap();
        result.knots()[1].parameter()
    };
    let a = exit(1);
    let b = exit(2);
    assert_eq!((a.parts().radicand, b.parts().radicand), (2, 8));
    assert_eq!(a.compare(b).unwrap(), Equal);
    let parts = a.parts();
    assert_eq!((parts.offset, parts.branch, parts.denominator), (0, 1, 16));
    assert_eq!((parts.constant, parts.coefficient), (32, 32));

    // 第三个参数为 (1+√(5+2√5))/6，两个互不相同的底根都参与。
    let arc = Arc { start: [2, -1], end: [2, 1], center: [0, 0], direction: Counterclockwise };
    let path = [point(-1, 1), point(5, 1)];
    let result = profile(path, arc, 1).unwrap();
    let c = result.knots()[2].parameter();
    assert_eq!(c.parts().radicand, 5);
    assert_eq!(a.compare(c).unwrap(), Less);
    assert_eq!(c.compare(b).unwrap(), Greater);
    assert_eq!(c.compare_ratio(5, 4).unwrap(), Less);
    assert_eq!(c.compare_ratio(1, 0).unwrap_err().code, cosmos_api::ErrorCode::ContractMismatch);
}

#[test]
fn near_cancellation_preserves_a_tiny_interval_at_the_p0_limit() {
    let m = 1_000_000_000;
    let path = [point(-m, -m), point(m, m)];
    let target = Arc {
        start: [m, m - 1], end: [m - 1, m], center: [-m, -m], direction: Counterclockwise,
    };
    // r−s²=221088625，首个径向边界 t=(√r−s)/√L 严格为正，且小于 1/(2³²−1)。
    let profile_at_limit = profile(path, target, 2_828_427_124).unwrap();
    assert_eq!(profile_at_limit.source(), path);
    assert_eq!(profile_at_limit.threshold_nm(), 2_828_427_124);
    assert!(matches!(profile_at_limit.target(), Arc { .. }));
    let knots = profile_at_limit.knots();
    assert_eq!(knots.len(), 3);
    assert_eq!((knots[0].at(), knots[0].after()), (Greater, Some(Greater)));
    assert_eq!(knots[1].parameter().compare_ratio(0, 1).unwrap(), Greater);
    assert_eq!(knots[1].parameter().compare_ratio(1, u32::MAX).unwrap(), Less);
    assert_eq!((knots[1].at(), knots[1].after()), (Equal, Some(Less)));
    assert_eq!(knots[2].at(), Less);
    let large = profile(path, target, u32::MAX).unwrap();
    assert_eq!(large.knots().len(), 2);
    assert_eq!(large.knots()[0].after(), Some(Less));
}

#[test]
fn direction_reversal_and_oblique_strip_preserve_real_contact() {
    let path = [point(0, 0), point(6, 0)];
    let target = Segment { start: [-2, -3], end: [8, 7] };
    let forward = profile(path, target, 1).unwrap();
    let backward = profile([path[1], path[0]], target, 1).unwrap();
    for (result, before, after) in [(&forward, Less, Greater), (&backward, Greater, Less)] {
        let knots = result.knots();
        assert_eq!(knots.len(), 3);
        assert_eq!(knots[0].after(), Some(before));
        assert_eq!((knots[1].at(), knots[1].after()), (Equal, Some(after)));
    }
    // 到 y=x−1 的距离等于 1 时 x=1+√2。反向路径上 t 改为 1−t。
    let t = forward.knots()[1].parameter();
    let u = backward.knots()[1].parameter();
    assert_eq!(t.compare_ratio(4, 10).unwrap(), Greater);
    assert_eq!(t.compare_ratio(41, 100).unwrap(), Less);
    assert_eq!(u.compare_ratio(59, 100).unwrap(), Greater);
    assert_eq!(u.compare_ratio(6, 10).unwrap(), Less);
}
