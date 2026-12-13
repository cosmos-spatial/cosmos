use core::{cmp::Ordering::{Equal,Greater},ops::Bound::{Included,Excluded,Unbounded}};
use cosmos_api::{
    ArcClearanceParameter as Time, ArcDirection::Counterclockwise, CancellationState, CircleTraversal,
    ClearanceCondition, ClearanceMap, ClearanceObstacle, ClearanceParameter,
    ClearanceRule::{AtLeast,StrictlyGreater}, ClearanceSupport, DirectedFragment::Arc,
    ErrorCode, ErrorStage, Point, RawPoint32, arc_obstacle_map, circle_obstacle_map, segment_obstacle_map,
};

fn p(x: i32,y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }
fn t(n: u32,d: u32) -> ClearanceParameter { ClearanceParameter::from_ratio(n,d).unwrap() }
fn obstacle(x: i32,y: i32,r: u32) -> ClearanceObstacle {
    ClearanceObstacle {support:ClearanceSupport::Point(p(x,y)),threshold_nm:r}
}
fn chart(i: u8,n: u64,d: u64) -> Time { Time::from_chart_ratio(i,n,d).unwrap() }

#[test]
fn a_missing_shared_endpoint_is_not_a_member_but_neighbors_keep_the_original_location() {
    let map: ClearanceMap = segment_obstacle_map([p(0,0),p(4,0)],&[obstacle(2,0,0)]).unwrap();
    let set = map.feasible(&[StrictlyGreater]).unwrap();
    assert!(map.locate(t(1,2)).unwrap().is_event());
    assert!(set.locate(t(1,2)).unwrap().is_none());
    for n in [1,3] {
        let pos = set.locate(t(n,4)).unwrap();
        assert!(pos.is_some());
        assert_eq!(pos.unwrap().group_index(),map.locate(t(n,4)).unwrap().group_index());
    }
}

#[test]
fn clipped_ties_keep_original_sources_and_reject_farther_feasible_states() {
    let map = segment_obstacle_map([p(0,0),p(10,0)],&[obstacle(5,0,2),obstacle(10,0,0)]).unwrap();
    let set = map.feasible(&[AtLeast,AtLeast]).unwrap();
    let window = set.within(Included(t(3,10)),Excluded(t(9,10))).unwrap();
    let best = window.nearest_to(p(5,1)).unwrap().unwrap();
    assert_eq!(best.len(),2);
    for k in [3,7] {
        let pos = best.locate(t(k*2,20)).unwrap().unwrap();
        assert!(pos.is_event());
        assert_eq!(pos.point().compare_nm([i64::from(k),0]).unwrap(),[Equal,Equal]);
        assert_eq!(pos.states().unwrap().iter().collect::<Vec<_>>(),[(0,Equal),(1,Greater)]);
    }
    assert!(set.locate(t(9,10)).unwrap().is_some());
    assert!(window.locate(t(9,10)).unwrap().is_none());
    assert!(window.locate(t(8,10)).unwrap().is_some());
    assert!(best.locate(t(8,10)).unwrap().is_none());
    assert!(best.locate(t(5,10)).unwrap().is_none());
}

#[test]
fn a_transferred_root_is_compared_by_value_and_a_limit_is_not_a_member() {
    let line = [p(0,0),p(8,0)];
    let other = segment_obstacle_map(line,&[obstacle(4,1,2)]).unwrap();
    let root = other.get(1).unwrap().parameter();
    let map = segment_obstacle_map(line,&[obstacle(8,0,0),obstacle(4,-1,2)]).unwrap();
    let set = map.feasible(&[AtLeast,AtLeast]).unwrap();
    let best = set.nearest_to(p(3,0)).unwrap().unwrap();
    let pos = best.locate(root).unwrap().unwrap();
    assert_eq!(pos.states().unwrap().iter().collect::<Vec<_>>(),[(0,Greater),(1,Equal)]);
    let strict = set.within(Unbounded,Excluded(root)).unwrap();
    let limit = strict.nearest_to(p(3,0)).unwrap().unwrap();
    assert!(!limit.attained());
    for time in [root,t(0,1)] {
        assert!(limit.locate(time).unwrap().is_none());
    }
    assert!(strict.locate(root).unwrap().is_none());
}

#[test]
fn a_singleton_and_a_constant_optimum_read_the_exact_same_interior_coordinate() {
    let map = segment_obstacle_map([p(2,3);2],&[]).unwrap();
    let set = map.feasible(&[]).unwrap();
    let run = set.within(Excluded(t(1,4)),Excluded(t(3,4))).unwrap();
    let best = run.nearest_to(p(9,1)).unwrap().unwrap();
    assert!(best.locate(t(1,4)).unwrap().is_none());
    let middle = best.locate(t(2,4)).unwrap().unwrap();
    assert!(!middle.is_event());
    assert_eq!(middle.parameter().compare(t(1,2)).unwrap(),Equal);
    assert_eq!(middle.point().compare_nm([2,3]).unwrap(),[Equal,Equal]);
    let one = set.within(Included(t(1,2)),Included(t(1,2))).unwrap();
    assert!(one.locate(t(1,2)).unwrap().is_some());
    assert!(one.locate(t(2,3)).unwrap().is_none());
}

#[test]
fn a_short_arc_rejects_out_of_domain_coordinates_even_for_an_empty_set() {
    let arc = Arc { center:[0,0],start:[5,0],end:[3,4],direction:Counterclockwise };
    let map = arc_obstacle_map(arc,&[obstacle(0,0,5)]).unwrap();
    let empty = map.feasible(&[StrictlyGreater]).unwrap();
    let all = map.feasible(&[AtLeast]).unwrap();
    let tail = chart(0,1,2);
    let view = all.within(Included(tail),Excluded(tail)).unwrap();
    let nearest = all.nearest_to(p(3,4)).unwrap().unwrap();
    assert!(empty.locate(tail).unwrap().is_none() && view.locate(tail).unwrap().is_none());
    let end = nearest.locate(tail).unwrap().unwrap();
    assert_eq!(end.states().unwrap().get(0),Some(Equal));
    for outside in [chart(0,3,4),chart(1,1,3)] {
        for err in [
            empty.locate(outside).err().unwrap(), view.locate(outside).err().unwrap(),
            nearest.locate(outside).err().unwrap(),
        ] {
            assert_eq!((err.code,err.stage),(ErrorCode::ContractMismatch,Some(ErrorStage::InputValidation)));
        }
    }
}

#[test]
fn full_turn_identity_and_an_open_centered_window_use_real_times() {
    let path = CircleTraversal { center:p(0,0), start:p(5,0), direction:Counterclockwise };
    let map = circle_obstacle_map(path,&[obstacle(0,5,0)]).unwrap();
    let set = map.feasible(&[AtLeast]).unwrap();
    let (a,b) = (chart(0,0,1),chart(3,1,1));
    let window = set.within(Excluded(a),Included(b)).unwrap();
    let closest = window.nearest_to(p(6,0)).unwrap().unwrap();
    assert!(closest.locate(a).unwrap().is_none());
    assert_eq!(closest.locate(b).unwrap().unwrap().group_index(),map.len()-1);
    let open = set.within(Excluded(a),Excluded(b)).unwrap();
    let constant = open.nearest_to(p(0,0)).unwrap().unwrap();
    assert!(constant.attained() && !constant.pair_attained());
    assert!(constant.locate(a).unwrap().is_none() && constant.locate(b).unwrap().is_none());
    let hit = constant.locate(chart(1,0,1)).unwrap().unwrap();
    assert_eq!(hit.point().compare_nm([0,5]).unwrap(),[Equal,Equal]);
    assert_eq!(hit.states().unwrap().get(0),Some(Equal));
    let single = map.feasible_by_group(&[0],&[ClearanceCondition::Equal]).unwrap();
    assert!(single.locate(chart(0,1,1)).unwrap().is_some());
    assert!(single.locate(chart(1,1,2)).unwrap().is_none());
}

#[test]
fn cancellation_is_observed_for_each_receiver_before_empty_or_successful_answers() {
    let map = segment_obstacle_map([p(0,0),p(10,0)],&[]).unwrap();
    let set = map.feasible(&[]).unwrap();
    let cut = set.within(Excluded(t(1,2)),Included(t(1,2))).unwrap();
    let best = set.nearest_to(p(5,1)).unwrap().unwrap();
    let state = CancellationState::new();
    state.request_cancel();
    let time = t(1,2);
    for e in [
        set.locate_with_cancel(time,state.token()).err().unwrap(),
        cut.locate_with_cancel(time,state.token()).err().unwrap(),
        best.locate_with_cancel(time,state.token()).err().unwrap(),
    ] {
        assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}
