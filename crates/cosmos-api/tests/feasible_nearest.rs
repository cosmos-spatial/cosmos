use core::{cmp::Ordering::{Equal,Greater,Less}, ops::Bound::{Excluded,Included,Unbounded}};
use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, ClearanceObstacle, ClearanceParameter,
    ClearanceRule::{AtLeast,StrictlyGreater}, ClearanceSupport, DirectedFragment::{Arc,Segment},
    ErrorCode, ErrorStage, FeasibleParameters, FeasibleWindow, Point, RawPoint32, segment_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }
fn t(n: u32, d: u32) -> ClearanceParameter { ClearanceParameter::from_ratio(n,d).unwrap() }

fn gap(x: i32, radius: u32) -> ClearanceObstacle {
    ClearanceObstacle { support:ClearanceSupport::Point(p(x,0)),threshold_nm:radius }
}

#[test]
fn a_closed_gap_has_two_equal_and_attainable_nearest_endpoints() {
    let obstacle = ClearanceObstacle { support:ClearanceSupport::Point(p(5,0)), threshold_nm:2 };
    let map = segment_obstacle_map([p(0,0),p(10,0)],&[obstacle]).unwrap();
    let set = map.feasible(&[AtLeast]).unwrap();
    let hits = FeasibleParameters::nearest_to(&set,p(5,1)).unwrap().unwrap();
    assert_eq!(hits.len(),2);
    assert_eq!(hits.get(0).unwrap().steps(10).unwrap(),Some(3..=3));
    assert_eq!(hits.get(1).unwrap().steps(10).unwrap(),Some(7..=7));
}

#[test]
fn equal_open_and_closed_limits_keep_only_the_hit_and_a_nearer_open_limit_cannot_be_skipped() {
    let map = segment_obstacle_map([p(0,0),p(10,0)],&[gap(5,2),gap(3,0)]).unwrap();
    let set = map.feasible(&[AtLeast,StrictlyGreater]).unwrap();
    let tied = set.nearest_to(p(5,0)).unwrap().unwrap();
    assert!(tied.attained() && !tied.is_empty());
    assert_eq!(tied.len(),1);
    assert_eq!(tied.get(0).unwrap().steps(10).unwrap(),Some(7..=7));
    assert_eq!(tied.infimum_pair().source().compare_nm([7,0]).unwrap(),[Equal,Equal]);
    assert!(tied.get(1).is_none() && tied.get(usize::MAX).is_none());
    let closer = set.nearest_to(p(4,0)).unwrap().unwrap();
    assert!(!closer.attained() && closer.is_empty());
    assert_eq!(closer.infimum_pair().compare_distance_nm(1).unwrap(),Equal);
    assert_eq!(closer.iter().len(),0);
}

#[test]
fn a_shared_open_cut_and_two_different_open_limits_are_both_unattained() {
    for radius in [0,2] {
        let map = segment_obstacle_map([p(10,0),p(0,0)],&[gap(5,radius)]).unwrap();
        let set = map.feasible(&[StrictlyGreater]).unwrap();
        assert_eq!(set.len(),2);
        let inf = set.nearest_to(p(5,0)).unwrap().unwrap();
        assert!(!inf.attained() && inf.get(0).is_none());
        assert_eq!(inf.infimum_pair().compare_distance_nm(u64::from(radius)).unwrap(),Equal);
    }
}

#[test]
fn interior_projection_outside_reference_and_clipped_windows_keep_the_original_parameter() {
    let map = segment_obstacle_map([p(0,0),p(4,2)],&[]).unwrap();
    let set = map.feasible(&[]).unwrap();
    for (reference,n) in [(p(1,1),3),(p(-2,1),0),(p(8,1),10)] {
        let hits = set.nearest_to(reference).unwrap().unwrap();
        assert_eq!(hits.get(0).unwrap().steps(10).unwrap(),Some(n..=n));
    }
    let window = set.within(Excluded(t(3,10)),Included(t(1,2))).unwrap();
    let inf = window.nearest_to(p(1,1)).unwrap().unwrap();
    assert!(!inf.attained());
    assert_eq!(inf.infimum_pair().compare_distance_nm(1).unwrap(),Less);
    let hi = FeasibleWindow::nearest_to(&window,p(8,1)).unwrap().unwrap();
    assert_eq!(hi.get(0).unwrap().steps(10).unwrap(),Some(5..=5));
    let empty = set.within(Excluded(t(1,2)),Included(t(1,2))).unwrap();
    assert!(empty.nearest_to(p(1,1)).unwrap().is_none());
}

#[test]
fn stationary_source_retains_even_an_open_time_window_and_the_limit_pair_is_owned() {
    let (run,pair) = {
        let map = segment_obstacle_map([p(0,0);2],&[]).unwrap();
        let set = map.feasible(&[]).unwrap();
        let window = set.within(Excluded(t(1,4)),Excluded(t(3,4))).unwrap();
        let hits = window.nearest_to(p(3,4)).unwrap().unwrap();
        assert!(hits.attained());
        assert_eq!(hits.len(),1);
        (hits.get(0).unwrap(),hits.infimum_pair())
    };
    assert!(!run.includes_lower() && !run.includes_upper());
    assert_eq!(run.steps(8).unwrap(),Some(3..=5));
    assert_eq!(pair.compare_distance_nm(5).unwrap(),Equal);
    assert_eq!(pair.get(0).unwrap().compare_nm([3,4]).unwrap(),[Equal,Equal]);
}

#[test]
fn volume_seventeen_distinguishes_a_quartic_minimum_from_its_unattained_limit() {
    let arc = ClearanceSupport::Fragment(Arc {
        center:[0,0],start:[1,-1],end:[1,1],direction:Counterclockwise,
    });
    let top = ClearanceSupport::Fragment(Segment { start:[0,2],end:[4,2] });
    let targets = [arc,top].map(|support| ClearanceObstacle { support,threshold_nm:1 });
    let map = segment_obstacle_map([p(0,1),p(4,1)],&targets).unwrap();
    let closed = map.feasible(&[AtLeast,AtLeast]).unwrap();
    let alpha = closed.get(1).unwrap().lower();
    let nearest = closed.nearest_to(p(2,1)).unwrap().unwrap();
    assert_eq!(nearest.get(0).unwrap().lower().compare(alpha).unwrap(),Equal);
    assert_eq!(nearest.infimum_pair().compare_distance_nm(1).unwrap(),Less);
    let first = closed.nearest_to(p(1,1)).unwrap().unwrap();
    assert_eq!(first.get(0).unwrap().lower().compare_ratio(0,1).unwrap(),Equal);
    let strict = map.feasible(&[StrictlyGreater,AtLeast]).unwrap();
    let window = strict.within(Included(t(1,4)),Unbounded).unwrap();
    let limit = window.nearest_to(p(2,1)).unwrap().unwrap();
    assert!(!limit.attained());
    assert_eq!(limit.infimum_pair().compare_distance_nm(0).unwrap(),Greater);
    assert_eq!(limit.infimum_pair().compare_distance_nm(1).unwrap(),Less);
}

#[test]
fn two_different_nested_radicals_can_switch_the_winning_side() {
    let a = ClearanceSupport::Circle { center:p(-1,0),through:p(0,1) };
    let b = ClearanceSupport::Circle { center:p(1,0),through:p(3,1) };
    let targets = [ClearanceObstacle {support:a,threshold_nm:1},ClearanceObstacle {support:b,threshold_nm:2}];
    // 两个间隙边界为 −1−√(2+2√2) 和 1+√(8+4√5)，其中点在 0 与 1 之间。
    for line in [[p(-6,1),p(6,1)],[p(6,1),p(-6,1)]] {
        let map = segment_obstacle_map(line,&targets).unwrap();
        let set = map.feasible(&[AtLeast,AtLeast]).unwrap();
        assert_eq!(set.len(),2);
        for (x,side) in [(0,Less),(1,Greater)] {
            let result = set.nearest_to(p(x,1)).unwrap().unwrap();
            assert_eq!(result.len(),1);
            assert_eq!(result.infimum_pair().source().compare_nm([0,1]).unwrap(),[side,Equal]);
        }
    }
}

#[test]
fn symmetric_nested_roots_remain_tied_with_a_large_projection_denominator() {
    let m = 1_000_000_000;
    let circle = ClearanceSupport::Circle { center:p(0,0),through:p(1,1) };
    let map = segment_obstacle_map([p(-m,1),p(m,1)],&[ClearanceObstacle { support:circle,threshold_nm:1 }]).unwrap();
    let set = map.feasible(&[AtLeast]).unwrap();
    let result = set.nearest_to(p(0,1)).unwrap().unwrap();
    assert_eq!(result.len(),2);
    for (i,run) in result.iter().enumerate() {
        assert_eq!(run.lower().compare(run.upper()).unwrap(),Equal);
        assert_eq!(run.lower().compare(t(1,2)).unwrap(),if i == 0 { Less } else { Greater });
    }
    assert_eq!(result.infimum_pair().compare_distance_nm(2).unwrap(),Greater);
    assert_eq!(result.infimum_pair().compare_distance_nm(3).unwrap(),Less);
}

#[test]
fn no_feasible_state_and_cancellation_do_not_become_unattained_solutions() {
    let map = segment_obstacle_map([p(0,0),p(4,0)],&[gap(2,3)]).unwrap();
    let set = map.feasible(&[AtLeast]).unwrap();
    assert!(set.nearest_to(p(2,1)).unwrap().is_none());
    let window = set.within(Unbounded,Unbounded).unwrap();
    let state = CancellationState::new();
    state.request_cancel();
    for err in [
        FeasibleParameters::nearest_to_with_cancel(&set,p(1,0),state.token()).err().unwrap(),
        FeasibleWindow::nearest_to_with_cancel(&window,p(1,0),state.token()).err().unwrap(),
    ] {
        assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}
