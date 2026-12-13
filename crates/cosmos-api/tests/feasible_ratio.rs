use core::{cmp::Ordering::Equal,ops::Bound::{Excluded,Included,Unbounded}};
use cosmos_api::{
    ArcClearanceParameter as Time, ArcDirection::Counterclockwise, CancellationState, CircleTraversal,
    ClearanceCondition, ClearanceObstacle, ClearanceParameter, ClearanceRule::StrictlyGreater,
    ClearanceSupport, DirectedFragment::Arc, ErrorCode, ErrorStage, Point, RawPoint32,
    arc_obstacle_map, circle_obstacle_map, segment_obstacle_map,
};

fn p(x: i32,y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }
fn t(n: u32,d: u32) -> ClearanceParameter { ClearanceParameter::from_ratio(n,d).unwrap() }
fn chart(i: u8,n: u64,d: u64) -> Time { Time::from_chart_ratio(i,n,d).unwrap() }
fn lap() -> CircleTraversal {
    CircleTraversal { center:p(0,0),start:p(5,0),direction:Counterclockwise }
}

#[test]
fn consecutive_excluded_fractions_require_the_sum_of_their_denominators() {
    let map = segment_obstacle_map([p(0,0),p(5,0)],&[]).unwrap();
    let set = map.feasible(&[]).unwrap();
    let view = set.within(Excluded(t(1,3)),Excluded(t(1,2))).unwrap();
    let run = view.get(0).unwrap();
    assert!(run.simplest_ratio(4).unwrap().is_none());
    let hit = run.simplest_ratio(5).unwrap();
    assert!(hit.is_some());
    let found = hit.unwrap();
    assert_eq!((found.parts().offset,found.parts().denominator),(2,5));
    assert!(view.locate(found).unwrap().is_some());
}

#[test]
fn isolated_irrational_roots_are_real_solutions_but_not_rational_samples() {
    let path = [p(0,0),p(10,0)];
    let gap = ClearanceObstacle {support:ClearanceSupport::Point(p(5,1)),threshold_nm:2};
    let map = segment_obstacle_map(path,&[gap]).unwrap();
    let only = map.feasible_by_group(&[0],&[ClearanceCondition::Equal]).unwrap();
    assert_eq!(only.len(),2);
    for run in only.iter() {
        assert!(run.simplest_ratio(u32::MAX).unwrap().is_none());
        assert!(only.locate(run.lower()).unwrap().is_some());
    }
    let set = map.feasible(&[StrictlyGreater]).unwrap();
    let view = set.within(Excluded(t(1,4)),Unbounded).unwrap();
    // 1/4 < t < (5−√3)/10，最简者为 2/7，1/3 已越过无理端点。
    let inside = view.get(0).unwrap().simplest_ratio(7).unwrap().unwrap();
    assert_eq!(inside.compare(t(2,7)).unwrap(),Equal);
    assert!(view.locate(inside).unwrap().is_some());
}

#[test]
fn a_rational_singleton_is_reduced_even_when_the_original_encoding_is_not() {
    let run = {
        let map = segment_obstacle_map([p(0,0),p(8,0)],&[]).unwrap();
        let set = map.feasible(&[]).unwrap();
        set.within(Included(t(6,14)),Included(t(9,21))).unwrap().get(0).unwrap()
    };
    assert!(run.simplest_ratio(6).unwrap().is_none());
    let sample = run.simplest_ratio(7).unwrap().unwrap().parts();
    assert_eq!((sample.offset,sample.denominator,sample.branch),(3,7,0));
}

#[test]
fn the_first_included_seam_wins_and_an_excluded_seam_does_not_leak_back_in() {
    let map = circle_obstacle_map(lap(),&[]).unwrap();
    let set = map.feasible(&[]).unwrap();
    let all = set.get(0).unwrap().simplest_ratio(1).unwrap().unwrap();
    assert_eq!(all.compare(chart(0,0,1)).unwrap(),Equal);
    let a = chart(0,1,1);
    let b = chart(1,1,1);
    for (left,right,expected) in [
        (Included(a),Included(b),a), (Excluded(a),Included(b),b),
        (Excluded(chart(0,1,3)),Excluded(chart(3,1,2)),a),
    ] {
        let view = set.within(left,right).unwrap();
        let sample = view.get(0).unwrap().simplest_ratio(1).unwrap().unwrap();
        assert_eq!(sample.compare(expected).unwrap(),Equal);
        assert!(view.locate(sample).unwrap().is_some());
    }
    let open = set.within(Excluded(a),Excluded(b)).unwrap();
    let best = open.nearest_to(p(0,0)).unwrap().unwrap();
    let run = best.get(0).unwrap();
    assert!(run.simplest_ratio(1).unwrap().is_none());
    let interior = run.simplest_ratio(2).unwrap().unwrap();
    assert_eq!(interior.compare(chart(1,1,2)).unwrap(),Equal);
    assert!(best.locate(interior).unwrap().is_some());
    let finish = chart(3,1,1);
    let last = set.within(Included(finish),Included(finish)).unwrap();
    let sample = last.get(0).unwrap().simplest_ratio(1).unwrap().unwrap();
    assert_eq!(sample.compare(finish).unwrap(),Equal);
}

#[test]
fn an_arc_interior_root_and_an_open_short_tail_keep_their_chart() {
    let arc = Arc { center:[0,0],start:[5,0],end:[3,4],direction:Counterclockwise };
    let map = arc_obstacle_map(arc,&[]).unwrap();
    let set = map.feasible(&[]).unwrap();
    // 右哨兵 1 超出短弧实际域。原闭终点 1/2 本身仍是可行且可选的时刻。
    let end = chart(0,1,2);
    let singleton = set.within(Included(end),Included(end)).unwrap().get(0).unwrap();
    assert!(singleton.simplest_ratio(1).unwrap().is_none());
    assert_eq!(singleton.simplest_ratio(2).unwrap().unwrap().compare(end).unwrap(),Equal);
    let best = set.nearest_to(p(1,1)).unwrap().unwrap();
    let irr = best.get(0).unwrap();
    assert!(irr.simplest_ratio(u64::MAX).unwrap().is_none());
    let view = set.within(Excluded(irr.upper()),Excluded(chart(0,1,2))).unwrap();
    let run = view.get(0).unwrap();
    assert!(run.simplest_ratio(6).unwrap().is_none());
    let sample = run.simplest_ratio(7).unwrap().unwrap();
    assert_eq!(sample.compare(chart(0,3,7)).unwrap(),Equal);
    assert!(view.locate(sample).unwrap().is_some());
}

#[test]
fn maximum_denominators_and_a_sum_larger_than_u64_do_not_require_enumeration() {
    let map = segment_obstacle_map([p(0,0),p(1,0)],&[]).unwrap();
    let set = map.feasible(&[]).unwrap();
    let q = u32::MAX;
    let run = set.within(Excluded(t(0,1)),Excluded(t(1,q-1))).unwrap().get(0).unwrap();
    assert_eq!(run.simplest_ratio(q).unwrap().unwrap().compare(t(1,q)).unwrap(),Equal);
    let map = circle_obstacle_map(lap(),&[]).unwrap();
    let set = map.feasible(&[]).unwrap();
    let d = u64::MAX;
    let s = |n,m| chart(2,n,m);
    for (a,b,answer) in [
        (s(0,1),s(1,d-1),s(1,d)),(s(d-2,d-1),s(1,1),s(d-1,d)),
    ] {
        let run = set.within(Excluded(a),Excluded(b)).unwrap().get(0).unwrap();
        assert!(run.simplest_ratio(d-1).unwrap().is_none());
        assert_eq!(run.simplest_ratio(d).unwrap().unwrap().compare(answer).unwrap(),Equal);
    }
    let narrow = set.within(Excluded(s(1,d)),Excluded(s(1,d-1))).unwrap();
    assert!(narrow.get(0).unwrap().simplest_ratio(d).unwrap().is_none());
}

#[test]
fn small_denominator_enumeration_agrees_across_all_endpoint_inclusions() {
    let map = segment_obstacle_map([p(0,0),p(1,0)],&[]).unwrap();
    let set = map.feasible(&[]).unwrap();
    for (lo,hi) in [(0,1),(0,17),(3,11),(7,8),(9,11),(13,14),(15,17)] {
        for (left,right) in [(false,false),(false,true),(true,false),(true,true)] {
            let edge = |i,include| if include { Included(t(i,17)) } else { Excluded(t(i,17)) };
            let view = set.within(edge(lo,left),edge(hi,right)).unwrap();
            let run = view.get(0).unwrap();
            for m in [1,3,6,10,17,34] {
                let expected = (1..=m).find_map(|d| (0..=d).find(|n| {
                    (17*n>lo*d || left && 17*n==lo*d) && (17*n<hi*d || right && 17*n==hi*d)
                }).map(|n| (i128::from(n),i128::from(d))));
                let found = run.simplest_ratio(m).unwrap().map(|v| (v.parts().offset,v.parts().denominator));
                assert_eq!(found,expected);
            }
        }
    }
}

#[test]
fn zero_limit_and_precancellation_are_not_empty_samples() {
    let map = segment_obstacle_map([p(0,0),p(1,0)],&[]).unwrap();
    let run = map.feasible(&[]).unwrap().get(0).unwrap();
    let invalid = run.simplest_ratio(0).unwrap_err();
    assert_eq!((invalid.code,invalid.stage),(ErrorCode::ContractMismatch,Some(ErrorStage::InputValidation)));
    let state = CancellationState::new();
    state.request_cancel();
    let err = run.simplest_ratio_with_cancel(1,state.token()).unwrap_err();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}
