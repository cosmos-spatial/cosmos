use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    ArcClearanceParameter, ArcDirection::{Clockwise, Counterclockwise}, CircleTraversal,
    ClearanceObstacle, ClearanceParameter, ClearancePoint, ClearanceSupport, DirectedFragment,
    ErrorCode, Grid, Point, RawPoint32, arc_obstacle_map, circle_obstacle_map, segment_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn line(source: [Point; 2], n: u32, d: u32) -> ClearancePoint {
    let map = segment_obstacle_map(source, &[]).unwrap();
    map.locate(ClearanceParameter::from_ratio(n, d).unwrap()).unwrap().point()
}

#[test]
fn detached_line_point_is_exact_and_rounds_half_to_even_on_both_axes() {
    let grid = Grid::nanometer();
    let path = [p(2, -2), p(0, 0)];
    let a = line(path, 1, 4);
    let b = line(path, 3, 4);
    assert!(matches!(grid.clearance_indices(a), Ok([2, -2])));
    assert_eq!(a.compare_nm([1, -1]).unwrap(), [Greater, Less]);
    assert_eq!(grid.clearance_indices(b).unwrap(), [0, 0]);
    // 改用奇数原点后，1.5 与 −1.5 的最近偶数格号都是 0。
    let shifted = Grid::new([1, -1], 1).unwrap();
    assert_eq!(shifted.clearance_indices(a).unwrap(), [0, 0]);
    assert_eq!(a.compare_nm([2, -2]).unwrap(), [Less, Greater]);
}

#[test]
fn a_tiny_arc_displacement_stays_on_the_correct_side_of_the_half_grid() {
    let source = CircleTraversal { center: p(0, 0), start: p(3, 0), direction: Counterclockwise };
    let map = circle_obstacle_map(source, &[]).unwrap();
    let point = |chart, n, d| map.locate(ArcClearanceParameter::from_chart_ratio(chart, n, d).unwrap())
        .unwrap().point();
    let grid = Grid::new([0, 0], 2).unwrap();
    let max = u64::MAX;
    let left = point(0, max-1, max);
    let tangent = point(1, 0, 1);
    let right = point(1, 1, max);
    // y 在接缝两侧均只比 3 nm 小约 10⁻³⁸ nm，舍入时必须分清是否恰在半格。
    assert_eq!(left.compare_nm([0, 3]).unwrap(), [Greater, Less]);
    assert_eq!(tangent.compare_nm([0, 3]).unwrap(), [Equal, Equal]);
    assert_eq!(right.compare_nm([0, 3]).unwrap(), [Less, Less]);
    assert_eq!(grid.clearance_indices(left).unwrap(), [0, 1]);
    assert_eq!(grid.clearance_indices(tangent).unwrap(), [0, 2]);
    assert_eq!(grid.clearance_indices(right).unwrap(), [0, 1]);
    for same in [point(0, 0, 1), point(3, 1, 1)] {
        assert_eq!(same.compare_nm([3, 0]).unwrap(), [Equal, Equal]);
    }
}

#[test]
fn exact_nested_radicals_survive_line_and_arc_coordinate_evaluation() {
    let obstacle = |center, through| ClearanceObstacle {
        support: ClearanceSupport::Circle { center, through }, threshold_nm: 1,
    };
    let segment = segment_obstacle_map([p(0,1), p(4,1)], &[obstacle(p(0,0), p(1,1))]).unwrap();
    // x=√(2+2√2)，在 2 与 2.5 之间。
    let exit = segment.locate(segment.get(1).unwrap().parameter()).unwrap().point();
    assert_eq!(exit.compare_nm([2,1]).unwrap(), [Greater, Equal]);
    assert_eq!(Grid::nanometer().clearance_indices(exit).unwrap(), [2,1]);
    let source = DirectedFragment::Arc {
        center: [0,0], start: [5,0], end: [0,5], direction: Counterclockwise,
    };
    let arc = arc_obstacle_map(source, &[obstacle(p(5,0), p(6,1))]).unwrap();
    // x=5−(√2±1)²/10，y=√(25−x²)，两个交点分别在 (5,0) 和 (4,2) 的最近格。
    assert_eq!(arc.len(), 4);
    for (i, expected, order) in [(1, [5,0], [Less, Greater]), (2, [4,2], [Greater, Greater])] {
        let hit = arc.locate(arc.get(i).unwrap().parameter()).unwrap().point();
        assert_eq!(hit.compare_nm(expected).unwrap(), order);
        assert_eq!(Grid::nanometer().clearance_indices(hit).unwrap(), expected);
    }
}

#[test]
fn actual_coordinates_may_leave_the_input_window() {
    let m = 1_000_000_000;
    let path = CircleTraversal { center: p(-m,-m), start: p(m,m), direction: Clockwise };
    let map = circle_obstacle_map(path, &[]).unwrap();
    let point = |i| map.locate(ArcClearanceParameter::from_chart_ratio(i,1,1).unwrap()).unwrap().point();
    let grid = Grid::nanometer();
    assert_eq!(grid.clearance_indices(point(0)).unwrap(), [1_000_000_000, -3_000_000_000]);
    assert_eq!(grid.clearance_indices(point(1)).unwrap(), [-3_000_000_000; 2]);
    let pitch = Grid::new([0,0], u32::MAX).unwrap();
    let k = pitch.clearance_indices(point(1)).unwrap();
    assert_eq!(k, [-1,-1]);
    assert_eq!(pitch.position_nm(k).unwrap(), [-4_294_967_295; 2]);
}

#[test]
fn extreme_grid_origin_and_cancellation_preserve_failures() {
    use cosmos_api::{CancellationState, ErrorStage};
    let zero = line([p(0,0); 2], 1, 3);
    assert_eq!(zero.compare_nm([i64::MIN, i64::MAX]).unwrap(), [Greater, Less]);
    let large = Grid::new([i64::MIN, 0], 1).unwrap();
    assert_eq!(large.clearance_indices(zero).unwrap_err().code, ErrorCode::CoordinateOutOfRange);
    let half = line([p(-1,0), p(0,0)], 1, 2);
    assert_eq!(large.clearance_indices(half).unwrap_err().code, ErrorCode::CoordinateOutOfRange);
    let shifted = Grid::new([i64::MAX, i64::MIN], 2).unwrap();
    let indices = shifted.clearance_indices(zero).unwrap();
    assert_eq!(indices, [-(1i64 << 62), 1i64 << 62]);
    assert_eq!(shifted.position_nm(indices).unwrap(), [-1,0]);
    let token = CancellationState::new();
    token.request_cancel();
    for err in [
        zero.compare_nm_with_cancel([0,0], token.token()).unwrap_err(),
        shifted.clearance_indices_with_cancel(zero, token.token()).unwrap_err(),
    ] {
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    }
}

#[test]
fn the_highest_point_inside_a_chart_is_an_exact_double_root() {
    let path = CircleTraversal { center: p(0,0), start: p(3,4), direction: Counterclockwise };
    let map = circle_obstacle_map(path, &[]).unwrap();
    let point = |n| map.locate(ArcClearanceParameter::from_chart_ratio(0,n,300).unwrap()).unwrap().point();
    assert_eq!(point(99).compare_nm([0,5]).unwrap(), [Greater, Less]);
    assert_eq!(point(100).compare_nm([0,5]).unwrap(), [Equal, Equal]);
    assert_eq!(point(101).compare_nm([0,5]).unwrap(), [Less, Less]);
    let map = circle_obstacle_map(CircleTraversal { start: p(0,5), ..path }, &[]).unwrap();
    let left = map.locate(ArcClearanceParameter::from_chart_ratio(0,1,2).unwrap()).unwrap().point();
    assert_eq!(left.compare_nm([0,3]).unwrap(), [Less, Equal]);
    assert_eq!(left.compare_nm([-4,3]).unwrap(), [Equal; 2]);
}
