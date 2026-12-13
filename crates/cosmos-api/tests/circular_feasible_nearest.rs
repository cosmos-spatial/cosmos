use core::{cmp::Ordering::{Equal,Greater,Less},ops::Bound::{Included,Excluded,Unbounded}};
use cosmos_api::{
    ArcClearanceParameter as Time, ArcDirection::{Clockwise,Counterclockwise}, CancellationState,
    CircleTraversal, ClearanceCondition, ClearanceObstacle, ClearanceRule::{AtLeast,StrictlyGreater},
    ClearanceSupport, DirectedFragment::Arc, ErrorCode, ErrorStage, Point, RawPoint32,
    arc_obstacle_map, circle_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }
fn t(i: u8,n: u64,d: u64) -> Time { Time::from_chart_ratio(i,n,d).unwrap() }
fn lap() -> CircleTraversal {
    CircleTraversal { center:p(0,0),start:p(5,0),direction:Counterclockwise }
}

fn gap(x: i32,y: i32,r: u32) -> ClearanceObstacle {
    ClearanceObstacle { support:ClearanceSupport::Point(p(x,y)),threshold_nm:r }
}

#[test]
fn two_equal_geometric_positions_can_give_three_winning_times() {
    let path = CircleTraversal { center:p(0,0), start:p(3,4), direction:Counterclockwise };
    let gap = ClearanceObstacle { support:ClearanceSupport::Point(p(3,0)), threshold_nm:4 };
    let map = circle_obstacle_map(path,&[gap]).unwrap();
    let set = map.feasible(&[AtLeast]).unwrap();
    let result = set.nearest_to(p(5,0)).unwrap().unwrap();
    assert_eq!(result.len(),3);
    assert_eq!(result.get(0).unwrap().lower().chart_index(),0);
    assert_eq!(result.get(2).unwrap().lower().chart_index(),3);
}

#[test]
fn departure_and_return_keep_independent_inclusion_even_when_the_geometric_limit_is_shared() {
    let map = circle_obstacle_map(lap(),&[]).unwrap();
    let set = map.feasible(&[]).unwrap();
    let (a,b) = (t(0,0,1),t(3,1,1));
    for (l,r,start,end) in [
        (Included(a),Included(b),true,true), (Excluded(a),Included(b),false,true),
        (Included(a),Excluded(b),true,false), (Excluded(a),Excluded(b),false,false),
    ] {
        let window = set.within(l,r).unwrap();
        let result = window.nearest_to(p(7,0)).unwrap().unwrap();
        assert_eq!(result.attained(),start||end);
        assert_eq!(result.pair_attained(),start||end);
        assert_eq!(result.infimum_pair().compare_distance_nm(2).unwrap(),Equal);
        assert_eq!(result.len(),usize::from(start)+usize::from(end));
        if start { assert_eq!(result.get(0).unwrap().lower().compare(a).unwrap(),Equal); }
        if end { assert_eq!(result.get(usize::from(start)).unwrap().lower().compare(b).unwrap(),Equal); }
        assert!(result.get(result.len()).is_none() && result.get(usize::MAX).is_none());
    }
}

#[test]
fn a_short_arc_uses_the_true_end_and_can_choose_either_side_of_an_exterior_direction() {
    let arc = Arc { center:[0,0],start:[5,0],end:[3,4],direction:Counterclockwise };
    let map = arc_obstacle_map(arc,&[]).unwrap();
    let set = map.feasible(&[]).unwrap();
    let (a,b) = (t(0,0,1),t(0,1,2));
    for (h,time) in [(p(5,-1),a),(p(0,1),b),(p(4,3),t(0,1,3))] {
        let result = set.nearest_to(h).unwrap().unwrap();
        assert!(result.attained() && result.pair_attained());
        assert_eq!(result.len(),1);
        assert_eq!(result.get(0).unwrap().lower().compare(time).unwrap(),Equal);
    }
    let inner = set.nearest_to(p(1,1)).unwrap().unwrap();
    let ray = inner.get(0).unwrap().lower();
    assert_eq!(ray.compare_ratio(1,3).unwrap(),Greater);
    assert_eq!(ray.compare_ratio(1,2).unwrap(),Less);
    assert_eq!(inner.infimum_pair().compare_distance_nm(3).unwrap(),Greater);
    assert_eq!(inner.infimum_pair().compare_distance_nm(4).unwrap(),Less);
    let both = set.nearest_to(p(-2,-1)).unwrap().unwrap();
    assert_eq!(both.len(),2);
    let window = set.within(Excluded(a),Unbounded).unwrap();
    let tie = window.nearest_to(p(-2,-1)).unwrap().unwrap();
    assert_eq!(tie.len(),1);
    assert_eq!(tie.infimum_pair().source().compare_nm([3,4]).unwrap(),[Equal,Equal]);
    let inf = window.nearest_to(p(5,-1)).unwrap().unwrap();
    assert!(inf.is_empty() && !inf.pair_attained());
    assert_eq!(inf.infimum_pair().compare_distance_nm(1).unwrap(),Equal);
}

#[test]
fn a_missing_interior_direction_is_not_replaced_by_a_farther_closed_end() {
    let map = circle_obstacle_map(lap(),&[gap(3,4,0)]).unwrap();
    let set = map.feasible(&[StrictlyGreater]).unwrap();
    let result = set.nearest_to(p(3,4)).unwrap().unwrap();
    assert!(!result.attained() && !result.pair_attained());
    assert_eq!(result.infimum_pair().compare_distance_nm(0).unwrap(),Equal);
    let window = set.within(Excluded(t(0,1,2)),Included(t(2,1,1))).unwrap();
    assert!(window.nearest_to(p(3,4)).unwrap().unwrap().is_empty());
}

#[test]
fn the_center_keeps_the_domain_and_distinguishes_an_open_boundary_representative() {
    let (pair,run) = {
        let map = circle_obstacle_map(lap(),&[gap(0,5,0),gap(0,-5,0)]).unwrap();
        let set = map.feasible(&[StrictlyGreater,StrictlyGreater]).unwrap();
        let all = set.nearest_to(p(0,0)).unwrap().unwrap();
        assert_eq!(all.len(),3);
        assert!(all.attained() && all.pair_attained());
        let view = set.within(Excluded(t(0,1,1)),Excluded(t(2,1,1))).unwrap();
        let result = view.nearest_to(p(0,0)).unwrap().unwrap();
        assert_eq!(result.len(),1);
        assert!(result.attained() && !result.pair_attained());
        (result.infimum_pair(),result.get(0).unwrap())
    };
    assert!(!run.includes_lower() && !run.includes_upper());
    assert_eq!(pair.compare_distance_nm(5).unwrap(),Equal);
    assert_eq!(pair.get(0).unwrap().compare_nm([0,0]).unwrap(),[Equal,Equal]);
}

#[test]
fn dependent_radicals_are_equal_and_two_distinct_bases_can_reverse_the_winner() {
    let one = ClearanceObstacle {
        support:ClearanceSupport::Circle { center:p(5,0),through:p(6,1) },threshold_nm:2,
    };
    let two = ClearanceObstacle {
        support:ClearanceSupport::Circle { center:p(5,-1),through:p(7,0) },threshold_nm:2,
    };
    for direction in [Clockwise,Counterclockwise] {
        let path = CircleTraversal { direction,..lap() };
        let map = circle_obstacle_map(path,&[one]).unwrap();
        let set = map.feasible(&[AtLeast]).unwrap();
        let pair = set.nearest_to(p(5,0)).unwrap().unwrap();
        assert_eq!(pair.len(),2);
        assert_eq!(pair.infimum_pair().compare_distance_nm(3).unwrap(),Greater);
        assert_eq!(pair.infimum_pair().compare_distance_nm(4).unwrap(),Less);
        let strict = map.feasible(&[StrictlyGreater]).unwrap();
        assert!(!strict.nearest_to(p(5,0)).unwrap().unwrap().attained());
        // 两个外侧界分别来自 2+√2 与 2+√5。第二圆的内侧小间隙被第一圆排除。
        let map = circle_obstacle_map(path,&[one,two]).unwrap();
        let set = map.feasible(&[AtLeast,AtLeast]).unwrap();
        assert_eq!(set.len(),1);
        for (h,side) in [(p(5,0),Greater),(p(5,-2),Less)] {
            let result = set.nearest_to(h).unwrap().unwrap();
            assert_eq!(result.len(),1);
            assert_eq!(result.infimum_pair().source().compare_nm([0,0]).unwrap()[1],side);
        }
    }
}

#[test]
fn full_width_ratios_straddle_the_same_axis_with_a_distinguishable_winner() {
    let m = 1_000_000_000;
    let path = CircleTraversal { center:p(-m,-m),start:p(m,m),direction:Clockwise };
    let map = circle_obstacle_map(path,&[]).unwrap();
    let set = map.feasible(&[]).unwrap();
    let d = u64::MAX;
    // 图 0 接近出发和图 3 接近返回。atan(1/d) > π/4−atan((d−1)/d)。
    let start = t(0,1,d);
    let end = t(3,d-1,d);
    let view = set.within(Included(start),Included(end)).unwrap();
    let result = view.nearest_to(p(m,m)).unwrap().unwrap();
    assert_eq!(result.len(),1);
    assert_eq!(result.get(0).unwrap().lower().compare(end).unwrap(),Equal);
    assert_eq!(result.infimum_pair().compare_distance_nm(0).unwrap(),Greater);
    assert_eq!(result.infimum_pair().compare_distance_nm(1).unwrap(),Less);
}

#[test]
fn isolated_lattice_positions_match_direct_dot_products_in_both_directions() {
    let points = [
        [5,0],[4,3],[3,4],[0,5],[-3,4],[-4,3],[-5,0],[-4,-3],[-3,-4],[0,-5],[3,-4],[4,-3],
    ];
    let targets = points.map(|[x,y]| gap(x,y,0));
    for direction in [Clockwise,Counterclockwise] {
        let map = circle_obstacle_map(CircleTraversal { direction,..lap() },&targets).unwrap();
        let set = map.feasible_by_group(&[0;12],&[ClearanceCondition::Equal]).unwrap();
        assert_eq!(set.len(),13);
        let mut order = points.to_vec();
        if matches!(direction,Clockwise) { order[1..].reverse(); }
        order.push(points[0]);
        for [x,y] in [[3,1],[-3,1],[-1,-3],[1,-3],[1,1],[-1,1],[-1,-1],[1,-1],[5,0],[0,-5],[0,0]] {
            let score = |&[u,v]: &[i32;2]| x*u+y*v;
            let best = order.iter().map(score).max().unwrap();
            let expected = order.iter().enumerate().filter(|(_,v)| score(v) == best)
                .map(|(i,_)| set.get(i).unwrap().lower()).collect::<Vec<_>>();
            let result = set.nearest_to(p(x,y)).unwrap().unwrap();
            assert_eq!(result.len(),expected.len());
            for (actual,truth) in result.iter().zip(expected) {
                assert!(actual.includes_lower() && actual.includes_upper());
                assert_eq!(actual.lower().compare(truth).unwrap(),Equal);
                assert_eq!(actual.upper().compare(truth).unwrap(),Equal);
            }
        }
    }
}

#[test]
fn empty_and_precancelled_arc_and_lap_queries_are_distinct() {
    let arc = Arc { center:[0,0],start:[5,0],end:[0,5],direction:Counterclockwise };
    let obstacles = [gap(0,0,5)];
    let map = arc_obstacle_map(arc,&obstacles).unwrap();
    let set = map.feasible(&[StrictlyGreater]).unwrap();
    let view = set.within(Unbounded,Unbounded).unwrap();
    let circle = circle_obstacle_map(lap(),&obstacles).unwrap();
    let full = circle.feasible(&[AtLeast]).unwrap();
    let cut = full.within(Included(t(1,1,3)),Excluded(t(1,1,3))).unwrap();
    let h = p(0,1);
    assert!(set.nearest_to(h).unwrap().is_none() && view.nearest_to(h).unwrap().is_none());
    assert!(cut.nearest_to(h).unwrap().is_none());
    let state = CancellationState::new();
    state.request_cancel();
    for error in [
        set.nearest_to_with_cancel(h,state.token()).err().unwrap(),
        view.nearest_to_with_cancel(h,state.token()).err().unwrap(),
        full.nearest_to_with_cancel(h,state.token()).err().unwrap(),
        cut.nearest_to_with_cancel(h,state.token()).err().unwrap(),
    ] {
        assert_eq!((error.code,error.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}
