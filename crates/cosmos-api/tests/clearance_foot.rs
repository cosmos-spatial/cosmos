use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    ArcClearanceParameter, ArcDirection::{Clockwise, Counterclockwise},
    CircleTraversal, ClearanceFootKind::{Start, End, SegmentInterior, Radial},
    ClearanceObstacle, ClearanceParameter, ClearancePoint, ClearanceSupport,
    DirectedFragment::{Arc, Segment}, Grid, Point, RawPoint32, arc_obstacle_map,
    circle_obstacle_map, segment_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn fixed(x: i32, y: i32) -> ClearancePoint {
    let map = segment_obstacle_map([p(x, y); 2], &[]).unwrap();
    map.locate(ClearanceParameter::from_ratio(1, 2).unwrap()).unwrap().point()
}

fn ring(center: Point, through: Point) -> ClearanceSupport {
    ClearanceSupport::Circle { center, through }
}

#[test]
fn an_oblique_projection_keeps_both_signed_half_grid_ties() {
    let target = ClearanceSupport::Fragment(Segment { start: [-5,5], end: [5,-5] });
    let feet = fixed(3,0).nearest_on(target).unwrap();
    let projected = feet.get(0);
    assert!(projected.is_some());
    let foot = projected.unwrap();
    assert_eq!(foot.kind(), SegmentInterior);
    assert!(feet.get(1).is_none());
    assert_eq!(foot.compare_nm([1,-1]).unwrap(), [Greater,Less]);
    assert_eq!(foot.compare_nm([2,-2]).unwrap(), [Less,Greater]);
    assert_eq!(Grid::nanometer().clearance_foot_indices(foot).unwrap(), [2,-2]);
    assert_eq!(Grid::new([1,-1], 1).unwrap().clearance_foot_indices(foot).unwrap(), [0,0]);
}

#[test]
fn ties_follow_the_input_orientation_and_a_whole_arc_has_no_finite_member_index() {
    for (direction, a, b) in [(Clockwise, -5, 5), (Counterclockwise, 5, -5)] {
        let arc = ClearanceSupport::Fragment(Arc {
            start: [a,0], end: [b,0], center: [0,0], direction,
        });
        let tie = fixed(0,-2).nearest_on(arc).unwrap();
        for (i, kind, x) in [(0, Start, a), (1, End, b)] {
            let foot = tie.get(i).unwrap();
            assert_eq!(foot.kind(), kind);
            assert_eq!(foot.compare_nm([i64::from(x),0]).unwrap(), [Equal; 2]);
        }
        assert!(tie.get(2).is_none() && tie.get(usize::MAX).is_none());
        assert!(fixed(0,0).nearest_on(arc).unwrap().get(0).is_none());
        let end = fixed(b,0).nearest_on(arc).unwrap().get(0).unwrap();
        assert_eq!(end.kind(), End);
        assert_eq!(Grid::nanometer().clearance_foot_indices(end).unwrap(), [i64::from(b),0]);
    }
    let target = ClearanceSupport::Point(p(3,-7));
    let fixed_foot = fixed(3,4).nearest_on(target).unwrap().get(0).unwrap();
    assert_eq!(fixed_foot.compare_nm([3,-7]).unwrap(), [Equal; 2]);
    assert!(fixed(0,0).nearest_on(ring(p(0,0),p(1,0))).unwrap().get(0).is_none());
}

#[test]
fn radial_comparisons_respect_both_signs_zero_and_a_dependent_root() {
    let bottom = ClearanceSupport::Fragment(Arc {
        start: [5,0], end: [-5,0], center: [0,0], direction: Clockwise,
    });
    let foot = fixed(-6,-8).nearest_on(bottom).unwrap().get(0).unwrap();
    assert_eq!(foot.kind(), Radial);
    assert_eq!(foot.compare_nm([-3,-4]).unwrap(), [Equal; 2]);
    assert_eq!(foot.compare_nm([-2,-5]).unwrap(), [Less, Greater]);
    assert_eq!(Grid::new([0,0], 2).unwrap().clearance_foot_indices(foot).unwrap(), [-2,-2]);
    let downward = fixed(0,-5).nearest_on(ring(p(0,0),p(1,1))).unwrap().get(0).unwrap();
    assert_eq!(downward.compare_nm([0,-1]).unwrap(), [Equal,Less]);
    let obstacle = ClearanceObstacle { support: ClearanceSupport::Point(p(0,0)), threshold_nm: 2 };
    let map = segment_obstacle_map([p(0,1),p(4,1)], &[obstacle]).unwrap();
    let point = map.locate(map.get(1).unwrap().parameter()).unwrap().point();
    // (√3,1) 沿向心方向投到单位圆，纵坐标恰为 1/2。
    let half = point.nearest_on(ring(p(0,0),p(1,0))).unwrap().get(0).unwrap();
    assert_eq!(Grid::nanometer().clearance_foot_indices(half).unwrap(), [1,0]);

    // 同一底根 √1 参与方程，负半格也应精确命中偶格边界。
    let unit = ring(p(0,0),p(1,0));
    let negative = segment_obstacle_map([p(0,-1),p(2,-1)], &[
        ClearanceObstacle { support: unit, threshold_nm: 1 },
    ]).unwrap();
    let point = negative.locate(negative.get(1).unwrap().parameter()).unwrap().point();
    let half = point.nearest_on(unit).unwrap().get(0).unwrap();
    assert_eq!(Grid::nanometer().clearance_foot_indices(half).unwrap(), [1,0]);
    assert_eq!(Grid::new([0,1],1).unwrap().clearance_foot_indices(half).unwrap(), [1,-2]);
}

#[test]
fn fourth_degree_events_project_without_freezing_rounded_source_coordinates() {
    let obstacle = |x| ClearanceObstacle { support: ring(p(x,0),p(x+1,1)), threshold_nm: 1 };
    let grid = Grid::nanometer();
    let diagonal = ClearanceSupport::Fragment(Segment { start: [-5,-5], end: [5,5] });
    let line = segment_obstacle_map([p(0,1),p(4,1)], &[obstacle(0)]).unwrap();
    let source = line.locate(line.get(1).unwrap().parameter()).unwrap().point();
    // x=√(2+2√2)，模为 1+√2。
    let on_line = source.nearest_on(diagonal).unwrap().get(0).unwrap();
    assert_eq!(on_line.compare_nm([1,2]).unwrap(), [Greater,Less]);
    let radius = source.nearest_on(ring(p(0,0),p(5,0))).unwrap().get(0).unwrap();
    assert_eq!(grid.clearance_foot_indices(radius).unwrap(), [5,2]);

    let path = Arc { start: [5,0], end: [0,5], center: [0,0], direction: Counterclockwise };
    let arc = arc_obstacle_map(path, &[obstacle(5)]).unwrap();
    for (i, x, order) in [(1,5,Less), (2,4,Greater)] {
        let source = arc.locate(arc.get(i).unwrap().parameter()).unwrap().point();
        let foot = source.nearest_on(diagonal).unwrap().get(0).unwrap();
        assert_eq!(foot.compare_nm([3,3]).unwrap(), [order; 2]);
        assert_eq!(grid.clearance_foot_indices(foot).unwrap(), [3,3]);
        // 距 (5,0) 为 ρ=√2±1。径向足点为 (5−ρ/2, √(25−ρ²/4))。
        let ray = source.nearest_on(ring(p(5,0),p(10,0))).unwrap().get(0).unwrap();
        assert_eq!(ray.compare_nm([x,5]).unwrap(), [Less; 2]);
        assert_eq!(grid.clearance_foot_indices(ray).unwrap(), [x,5]);
    }
}

#[test]
fn the_radial_half_grid_at_a_chart_seam_is_not_a_tolerance_band() {
    let path = CircleTraversal { center: p(0,0), start: p(3,0), direction: Counterclockwise };
    let circle = circle_obstacle_map(path, &[]).unwrap();
    let grid = Grid::new([0,0],2).unwrap();
    let max = u64::MAX;
    for (chart,n,d,k) in [(0,max-1,max,1),(1,0,1,2),(1,1,max,1)] {
        let param = ArcClearanceParameter::from_chart_ratio(chart,n,d).unwrap();
        let point = circle.locate(param).unwrap().point();
        let radial = point.nearest_on(ring(p(0,0),p(0,3))).unwrap().get(0).unwrap();
        assert_eq!(grid.clearance_foot_indices(radial).unwrap(), [0,k]);
    }
}

#[test]
fn full_scale_positions_keep_their_range_and_cancellation_contracts() {
    use cosmos_api::{CancellationState, ErrorCode, ErrorStage};
    let m = 1_000_000_000;
    let corner = p(-m,-m);
    let path = CircleTraversal { center: corner, start: p(m,m), direction: Clockwise };
    let map = circle_obstacle_map(path, &[]).unwrap();
    let far = map.locate(ArcClearanceParameter::from_chart_ratio(1,1,1).unwrap()).unwrap().point();
    let foot = far.nearest_on(ring(corner,p(m,m))).unwrap().get(0).unwrap();
    assert_eq!(foot.compare_nm([i64::MIN,i64::MAX]).unwrap(), [Greater,Less]);
    assert_eq!(Grid::nanometer().clearance_foot_indices(foot).unwrap(), [-3_000_000_000; 2]);
    let normal = ClearanceSupport::Fragment(Segment { start: [m,-m], end: [-m,m] });
    let zero = far.nearest_on(normal).unwrap().get(0).unwrap();
    assert_eq!(zero.compare_nm([0,0]).unwrap(), [Equal; 2]);
    let huge = Grid::new([i64::MIN,0],1).unwrap();
    assert_eq!(huge.clearance_foot_indices(zero).unwrap_err().code, ErrorCode::CoordinateOutOfRange);
    let token = CancellationState::new();
    token.request_cancel();
    for err in [
        foot.compare_nm_with_cancel([0,0], token.token()).unwrap_err(),
        huge.clearance_foot_indices_with_cancel(foot, token.token()).unwrap_err(),
    ] {
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    }
}
