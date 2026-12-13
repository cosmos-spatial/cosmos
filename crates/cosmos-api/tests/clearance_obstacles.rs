use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    ClearanceObstacle, ClearanceSupport::{self, Circle, Fragment}, DirectedFragment::Segment,
    Point, RawPoint32, segment_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn obstacle(support: ClearanceSupport, threshold_nm: u32) -> ClearanceObstacle {
    ClearanceObstacle { support, threshold_nm }
}

#[test]
fn a_center_point_and_a_circle_are_distinct_obstacles() {
    let origin = p(0, 0);
    let circle = Circle { center: origin, through: p(3, 4) };
    let targets = [
        obstacle(ClearanceSupport::Point(origin), 0),
        obstacle(circle, 5),
        obstacle(circle, 0),
        obstacle(Fragment(Segment { start: [1, -1], end: [1, 1] }), 2),
    ];
    let map = segment_obstacle_map([origin; 2], &targets).unwrap();
    assert_eq!(map.target_count(), 4);
    assert_eq!(map.len(), 2);
    for event in map.iter() {
        let signs: Vec<_> = event.changes().map(|row| row.at).collect();
        assert_eq!(signs, [Equal, Equal, Greater, Less]);
    }
}

#[test]
fn coincident_circle_and_repeated_points_at_an_arc_seam_bind_three_ids() {
    use cosmos_api::{ArcDirection::Counterclockwise, DirectedFragment::Arc, arc_obstacle_map};
    let path = Arc { start: [5, 0], end: [-5, 0], center: [0, 0], direction: Counterclockwise };
    let pt = obstacle(ClearanceSupport::Point(p(0, 5)), 0);
    let circle = obstacle(Circle { center: p(0, 0), through: p(3, 4) }, 0);
    let targets = [pt, circle, pt];
    let result = arc_obstacle_map(path, &targets).unwrap();
    assert_eq!(result.cost().borrowed_bytes, core::mem::size_of_val(&targets) as u64);
    assert_eq!(result.len(), 3);
    let seam = result.get(1).unwrap();
    assert_eq!(seam.parameter().chart_index(), 0);
    assert_eq!(seam.parameter().compare_ratio(1, 1).unwrap(), Equal);
    assert_eq!(seam.changes().map(|r| r.index).collect::<Vec<_>>(), [0, 2]);
    assert_eq!(seam.at().equal(), 3);
    assert_eq!(seam.after().unwrap().equal(), 1);
    assert_eq!(seam.after().unwrap().greater(), 2);
    let just_circle = arc_obstacle_map(path, &[circle]).unwrap();
    assert_eq!(just_circle.len(), 2);
    assert_eq!(just_circle.get(0).unwrap().after().unwrap().equal(), 1);
}

#[test]
fn circle_with_irrational_radius_equals_the_union_of_both_half_arcs() {
    use cosmos_api::{
        ArcDirection::Counterclockwise, ClearanceCondition, ClearanceTarget, DirectedFragment::Arc,
        arc_clearance_map, arc_obstacle_map,
    };
    let path = Arc { start: [5, 0], end: [-5, 0], center: [0, 0], direction: Counterclockwise };
    let circle = obstacle(Circle { center: p(0, 5), through: p(1, 6) }, 1);
    let halves = [[1, 6], [-1, 4]].map(|start| ClearanceTarget {
        fragment: Arc {
            start, end: [-start[0], 10 - start[1]], center: [0, 5], direction: Counterclockwise,
        },
        threshold_nm: 1,
    });
    let one = arc_obstacle_map(path, &[circle]).unwrap();
    let two = arc_clearance_map(path, &halves).unwrap();
    assert_eq!(one.len(), 6);
    assert_eq!((one.target_count(), two.target_count()), (1, 2));
    // 源弧先后穿越半径 √2±1 的两道边界，圆心位于图接缝，两侧共四次等号。
    for rule in [ClearanceCondition::Equal, ClearanceCondition::AtMost, ClearanceCondition::StrictlyGreater] {
        let a = one.feasible_by_group(&[0], &[rule]).unwrap();
        let b = two.feasible_by_group(&[0, 0], &[rule]).unwrap();
        if rule == ClearanceCondition::Equal { assert_eq!(a.len(), 4); }
        assert_eq!(a.len(), b.len());
        for (left, right) in a.iter().zip(b.iter()) {
            assert_eq!(left.lower().compare(right.lower()).unwrap(), Equal);
            assert_eq!(left.upper().compare(right.upper()).unwrap(), Equal);
            assert_eq!(left.includes_lower(), right.includes_lower());
            assert_eq!(left.includes_upper(), right.includes_upper());
        }
    }
}

#[test]
fn a_circle_larger_than_the_window_preserves_the_tiny_inner_root() {
    let m = 1_000_000_000;
    let (center, through) = (p(-m, -m), p(m, m));
    let circle = Circle { center, through };
    // 唯一位于输入窗内的圆周点为 through。t=1−s/√(8×10¹⁸)，严格大于零。
    let path = [center, through];
    let result = segment_obstacle_map(path, &[obstacle(circle, 2_828_427_124)]).unwrap();
    assert_eq!(result.len(), 3);
    assert_eq!(result.get(0).unwrap().at().greater(), 1);
    let cross = result.get(1).unwrap();
    assert_eq!(cross.at().equal(), 1);
    assert_eq!(cross.after().unwrap().less(), 1);
    let t = cross.parameter();
    assert_eq!(t.compare_ratio(1, 4_000_000_000).unwrap(), Greater);
    assert_eq!(t.compare_ratio(1, 3_000_000_000).unwrap(), Less);
    let larger = segment_obstacle_map(path, &[obstacle(circle, 2_828_427_125)]).unwrap();
    assert_eq!(larger.len(), 2);
    assert_eq!(larger.get(0).unwrap().after().unwrap().less(), 1);
}

#[test]
fn inactive_inner_bound_does_not_add_false_equalities() {
    let circle = Circle { center: p(0, 0), through: p(1, 0) };
    let path = [p(-5, 0), p(5, 0)];
    let result = segment_obstacle_map(path, &[obstacle(circle, 3)]).unwrap();
    // 仅 x=±4，不能把负的内径平方后再接受 x=±2。
    assert_eq!(result.len(), 4);
    for (i, n) in [(1, 1), (2, 9)] {
        let event = result.get(i).unwrap();
        assert_eq!(event.at().equal(), 1);
        assert_eq!(event.parameter().compare_ratio(n, 10).unwrap(), Equal);
    }
    assert_eq!(result.get(1).unwrap().after().unwrap().less(), 1);
    let tangent = obstacle(ClearanceSupport::Point(p(0, 1)), 1);
    let point_result = segment_obstacle_map(path, &[tangent]).unwrap();
    let event = point_result.get(1).unwrap();
    assert_eq!(point_result.len(), 3);
    assert_eq!(event.at().equal(), 1);
    assert_eq!(event.after().unwrap().greater(), 1);
    assert_eq!(event.parameter().compare_ratio(1, 2).unwrap(), Equal);
}

#[test]
fn validation_index_cancel_and_empty_inputs_keep_the_batch_contract() {
    use cosmos_api::{
        ArcDirection::Clockwise, CancellationState, DirectedFragment::Arc, ErrorCode, ErrorStage,
        arc_obstacle_map, arc_obstacle_map_with_cancel, segment_obstacle_map_with_cancel,
    };
    let a = p(0, 0);
    let source = Arc { start: [1, 0], end: [0, 1], center: [0, 0], direction: Clockwise };
    let bad = [
        obstacle(ClearanceSupport::Point(a), 0),
        obstacle(Circle { center: a, through: a }, u32::MAX),
        obstacle(Fragment(Segment { start: [0, 0], end: [0, 0] }), u32::MAX),
    ];
    let state = CancellationState::new();
    for err in [
        segment_obstacle_map([a; 2], &bad).err().unwrap(),
        arc_obstacle_map(source, &bad).err().unwrap(),
    ] {
        assert_eq!(err.code, ErrorCode::ContractMismatch);
        assert_eq!((err.stage, err.input_index), (Some(ErrorStage::InputValidation), Some(1)));
    }
    assert_eq!(segment_obstacle_map([a; 2], &[]).unwrap().len(), 2);
    let empty = arc_obstacle_map(source, &[]).unwrap();
    assert_eq!(empty.get(1).unwrap().parameter().chart_index(), 2);
    let token = state.token();
    let map = segment_obstacle_map_with_cancel([a; 2], &bad[..1], token).unwrap();
    let bytes = core::mem::size_of_val(&bad[0]) + token.borrowed_state_bytes();
    assert_eq!(map.cost().borrowed_bytes, bytes as u64);
    state.request_cancel();
    assert_eq!(arc_obstacle_map_with_cancel(source, &bad, token).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(segment_obstacle_map_with_cancel([a; 2], &bad, token).err().unwrap().code, ErrorCode::Cancelled);
}

// 旧门面允许独立取得方法项，不依赖接收者或目标函数类型来推断泛型。
const _: () = {
    use cosmos_api::{
        ArcClearanceProfile, ClearanceEvent, ClearanceMap, ClearanceProfile,
        FeasibleInterval, FeasibleParameters,
    };
    let _ = ClearanceProfile::target;
    let _ = ArcClearanceProfile::source;
    let _ = ClearanceMap::get;
    let _ = ClearanceEvent::parameter;
    let _ = FeasibleParameters::get;
    let _ = FeasibleInterval::lower;
};

#[test]
fn legacy_profile_method_items_infer_the_original_target_type() {
    use cosmos_api::{ArcClearanceProfile, ClearanceProfile};
    assert_eq!(None.as_ref().map(ClearanceProfile::threshold_nm), None);
    assert_eq!(None.as_ref().map(ArcClearanceProfile::threshold_nm), None);
}
