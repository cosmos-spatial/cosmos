use core::cmp::Ordering::{Equal, Less};
use cosmos_api::{
    ArcDirection::{Clockwise, Counterclockwise}, CircleTraversal, ClearanceCondition,
    ClearanceObstacle, ClearanceSupport, Point, RawPoint32, circle_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn lap() -> CircleTraversal {
    CircleTraversal { center: p(0, 0), start: p(5, 0), direction: Counterclockwise }
}

fn at(point: Point, threshold_nm: u32) -> ClearanceObstacle {
    ClearanceObstacle { support: ClearanceSupport::Point(point), threshold_nm }
}

#[test]
fn departure_and_return_at_the_same_point_are_two_distinct_instants() {
    let path = lap();
    let map = circle_obstacle_map(path, &[at(path.start, 0)]).unwrap();
    assert_eq!(map.len(), 2);
    let (a, b) = (map.get(0).unwrap(), map.get(1).unwrap());
    assert_eq!(a.at().equal(), 1);
    assert_eq!(b.at().equal(), 1);
    assert_eq!(a.after().unwrap().greater(), 1);
    assert!(b.after().is_none());
    assert_eq!(a.parameter().chart_index(), 0);
    assert_eq!(b.parameter().chart_index(), 3);
    assert_eq!(a.parameter().compare_ratio(0, 1).unwrap(), Equal);
    assert_eq!(b.parameter().compare_ratio(1, 1).unwrap(), Equal);
    assert_eq!(a.parameter().compare(b.parameter()).unwrap(), Less);
    let hits = map.feasible_by_group(&[0], &[ClearanceCondition::Equal]).unwrap();
    assert_eq!(hits.len(), 2);
    for item in hits.iter() {
        assert_eq!(item.lower().compare(item.upper()).unwrap(), Equal);
        assert!(item.includes_lower() && item.includes_upper());
    }
}

#[test]
fn direction_reverses_the_two_open_sides_of_the_anchor() {
    use core::cmp::Ordering::Greater;
    // 半径 5，距 (3,0) 为 4 的位置恰为 (3,±4)。行程首尾都是 (3,4)。
    for (direction, first, last, index, n, d) in [
        (Counterclockwise, Greater, Less, 2, 3, 4),
        (Clockwise, Less, Greater, 1, 1, 7),
    ] {
        let path = CircleTraversal { center: p(0, 0), start: p(3, 4), direction };
        let map = circle_obstacle_map(path, &[at(p(3, 0), 4)]).unwrap();
        assert_eq!(map.len(), 3);
        assert_eq!(map.source().start, p(3, 4));
        let (a, b, c) = (map.get(0).unwrap(), map.get(1).unwrap(), map.get(2).unwrap());
        assert_eq!(a.at().equal(), 1);
        assert_eq!(a.after().unwrap().minimum_margin(), Some(first));
        assert_eq!(b.at().equal(), 1);
        assert_eq!(b.parameter().chart_index(), index);
        assert_eq!(b.parameter().compare_ratio(n, d).unwrap(), Equal);
        assert_eq!(b.after().unwrap().minimum_margin(), Some(last));
        assert_eq!(c.at().equal(), 1);
        assert!(c.after().is_none());
    }
}

#[test]
fn an_admissible_neighborhood_of_the_anchor_has_two_traversal_components() {
    let path = lap();
    let map = circle_obstacle_map(path, &[at(path.start, 6)]).unwrap();
    let result = map.feasible_by_group(&[0], &[ClearanceCondition::AtMost]).unwrap();
    assert_eq!(result.len(), 2);
    let (a, b) = (result.get(0).unwrap(), result.get(1).unwrap());
    assert!(a.includes_lower() && a.includes_upper() && b.includes_lower() && b.includes_upper());
    assert_eq!(a.lower().compare_ratio(0, 1).unwrap(), Equal);
    assert_eq!(a.upper().chart_index(), 0);
    assert_eq!(a.upper().compare_ratio(3, 4).unwrap(), Equal);
    assert_eq!(b.lower().chart_index(), 3);
    assert_eq!(b.lower().compare_ratio(1, 7).unwrap(), Equal);
    assert_eq!(b.upper().compare_ratio(1, 1).unwrap(), Equal);
}

#[test]
fn each_interior_seam_has_one_tangent_and_a_coincident_circle_is_constant() {
    use cosmos_api::{CircleFeasibleParameters, ClearanceRule::AtLeast};
    let path = lap();
    let circle = ClearanceObstacle {
        support: ClearanceSupport::Circle { center: path.center, through: p(3, 4) }, threshold_nm: 0,
    };
    let targets = [circle, at(p(0, 6), 1), at(p(-6, 0), 1), at(p(0, -6), 1)];
    let map = circle_obstacle_map(path, &targets).unwrap();
    assert_eq!(map.len(), 5);
    for i in 1..4 {
        let seam = map.get(i).unwrap();
        assert_eq!(seam.parameter().chart_index(), i as u8 - 1);
        assert_eq!(seam.parameter().compare_ratio(1, 1).unwrap(), Equal);
        assert_eq!(seam.at().equal(), 2);
        assert_eq!(seam.after().unwrap().equal(), 1);
        assert_eq!(seam.changes().len(), 1);
        assert_eq!(seam.changes().next().unwrap().index, i as u32);
    }
    let full: CircleFeasibleParameters<'_> = map.feasible(&[AtLeast; 4]).unwrap();
    assert_eq!(full.len(), 1);
    let entry = full.get(0).unwrap();
    assert_eq!(entry.lower().chart_index(), 0);
    assert_eq!(entry.upper().chart_index(), 3);
    assert!(entry.includes_lower() && entry.includes_upper());
}

#[test]
fn the_only_in_window_circle_point_can_anchor_a_whole_lap() {
    use cosmos_api::{CancellationState, circle_obstacle_map_with_cancel};
    let m = 1_000_000_000;
    let path = CircleTraversal { center: p(-m, -m), start: p(m, m), direction: Clockwise };
    let targets = [at(path.start, u32::MAX)];
    let state = CancellationState::new();
    let map = circle_obstacle_map_with_cancel(path, &targets, state.token()).unwrap();
    let bytes = core::mem::size_of_val(&targets) + state.token().borrowed_state_bytes();
    assert_eq!(map.cost().borrowed_bytes, bytes as u64);
    // 四分之一周的弦长 4 m，半周弦长 4√2 m。u32 最大整纳米阈值处有两次穿越。
    assert_eq!(map.len(), 4);
    assert_eq!(map.get(0).unwrap().at().less(), 1);
    assert_eq!(map.get(1).unwrap().parameter().chart_index(), 1);
    assert_eq!(map.get(1).unwrap().after().unwrap().greater(), 1);
    assert_eq!(map.get(2).unwrap().parameter().chart_index(), 2);
    assert_eq!(map.get(3).unwrap().at().less(), 1);
}

#[test]
fn empty_batch_source_validation_and_cancellation_keep_their_order() {
    use cosmos_api::{CancellationState, ErrorCode, ErrorStage, circle_obstacle_map_with_cancel};
    let path = lap();
    let empty = circle_obstacle_map(path, &[]).unwrap();
    assert_eq!(empty.len(), 2);
    assert_eq!(empty.get(1).unwrap().parameter().chart_index(), 3);
    assert_eq!(empty.feasible_by_group(&[], &[]).unwrap().len(), 1);
    let bad = CircleTraversal { start: path.center, ..path };
    let err = circle_obstacle_map(bad, &[]).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::ContractMismatch, Some(ErrorStage::InputValidation)));
    let invalid = ClearanceObstacle {
        support: ClearanceSupport::Circle { center: path.center, through: path.center }, threshold_nm: 0,
    };
    let err = circle_obstacle_map(path, &[at(path.start, 0), invalid]).err().unwrap();
    assert_eq!(err.input_index, Some(1));
    let state = CancellationState::new();
    state.request_cancel();
    let err = circle_obstacle_map_with_cancel(bad, &[], state.token()).err().unwrap();
    assert_eq!(err.code, ErrorCode::Cancelled);
}

#[test]
fn sparse_lap_storage_scales_with_endpoints_without_full_per_target_tables() {
    use core::cmp::Ordering::Greater;
    let costs = [128, 256].map(|n| {
        let targets: Vec<_> = (0..n).map(|i| at(p(500 + i, 0), 1)).collect();
        let path = lap();
        let map = circle_obstacle_map(path, &targets).unwrap();
        assert_eq!(map.len(), 2);
        for (k, group) in map.iter().enumerate() {
            assert_eq!(group.at().greater(), n as u32);
            assert_eq!(group.changes().len(), targets.len());
            for (i, change) in group.changes().enumerate() {
                assert_eq!((change.index, change.at), (i as u32, Greater));
                assert_eq!(change.after, (k == 0).then_some(Greater));
            }
        }
        let cost = map.cost();
        assert_eq!(cost.borrowed_bytes, size_of_val(targets.as_slice()) as u64);
        cost.peak_controlled_bytes
    });
    // 不为每个新增的恒值目标驻留整张四图切点表。固定控制和独占数值区与 N 无关。
    let full_tables = 128 * 53 * size_of::<cosmos_api::ArcClearanceKnot>() as u64;
    assert!(costs[1] - costs[0] < full_tables / 4);
}

#[test]
fn strict_bounds_and_exact_crossings_preserve_mixed_groups() {
    use ClearanceCondition::{Equal as On, StrictlyGreater, StrictlyLess};
    let path = lap();
    let targets = [
        at(p(9, 9), 5), at(path.center, 8), at(p(0, 6), 1), at(p(3, 0), 4),
    ].repeat(32);
    let groups = [0, 1, 2, 3].repeat(32);
    let map = circle_obstacle_map(path, &targets).unwrap();
    assert_eq!(map.len(), 5);
    for (k, event) in map.iter().enumerate() {
        let indices: Vec<_> = event.changes().map(|row| row.index).collect();
        let expected: Vec<_> = match k {
            0 | 4 => (0..128).collect(),
            2 => (0..32).map(|i| 4*i+2).collect(),
            _ => (0..32).map(|i| 4*i+3).collect(),
        };
        assert_eq!(indices, expected);
    }
    let hits = map.feasible_by_group(&groups, &[StrictlyGreater, StrictlyLess, On, StrictlyGreater]).unwrap();
    // 两个严格条件恒成立。接缝 (0,5) 为唯一切点，到 (3,0) 的距离为 √34。
    assert_eq!(hits.len(), 1);
    let hit = hits.iter().next().unwrap();
    assert!(hit.includes_lower() && hit.includes_upper());
    assert_eq!(hit.lower().chart_index(), 0);
    assert_eq!(hit.lower().compare_ratio(1, 1).unwrap(), Equal);
    assert_eq!(hit.lower().compare(hit.upper()).unwrap(), Equal);
}
