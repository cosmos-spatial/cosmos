use core::{cmp::Ordering::{Equal,Greater,Less}, ops::Bound::{Excluded,Included}};
use cosmos_api::{
    CancellationState, ClearanceObstacle, ClearanceParameter, ClearanceRule::{AtLeast,StrictlyGreater},
    ClearanceSupport, ErrorCode, ErrorStage, Point, RawPoint32, segment_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }
fn t(n: u32, d: u32) -> ClearanceParameter { ClearanceParameter::from_ratio(n,d).unwrap() }

fn gap(x: i32, radius: u32) -> ClearanceObstacle {
    ClearanceObstacle { support:ClearanceSupport::Point(p(x,0)),threshold_nm:radius }
}

#[test]
fn a_continuous_optimum_between_steps_has_two_adjacent_discrete_winners() {
    let map = segment_obstacle_map([p(0,0),p(10,0)],&[]).unwrap();
    let set = map.feasible(&[]).unwrap();
    assert_eq!(set.nearest_to(p(5,2)).unwrap().unwrap().get(0).unwrap().steps(5).unwrap(),None);
    let steps = set.step_ranges(5).unwrap();
    let result = steps.nearest_to(p(5,2)).unwrap().unwrap();
    assert_eq!(result.len(),1);
    assert_eq!(result.iter().next(),Some(2..=3));
}

#[test]
fn a_gap_separates_two_optimal_steps_and_the_pairs_are_bound_to_the_original_path() {
    let steps = {
        let map = segment_obstacle_map([p(10,0),p(0,0)],&[gap(5,2)]).unwrap();
        let set = map.feasible(&[StrictlyGreater]).unwrap();
        set.step_ranges(10).unwrap()
    };
    let pair = {
        let result = steps.nearest_to(p(5,4)).unwrap().unwrap();
        assert_eq!(result.iter().collect::<Vec<_>>(),[2..=2,8..=8]);
        assert_eq!((result.divisions(),result.step_count()),(10,2));
        assert_eq!((result.first_step(),result.last_step()),(2,8));
        assert!(result.contains(8) && !result.contains(3) && !result.contains(5));
        assert!(result.pair(3).is_none() && result.pair(u32::MAX).is_none());
        assert!(result.get(2).is_none() && result.get(usize::MAX).is_none());
        assert_eq!(result.pair(2).unwrap().source().compare_nm([8,0]).unwrap(),[Equal,Equal]);
        result.pair(8).unwrap()
    };
    drop(steps);
    assert_eq!(pair.source().compare_nm([2,0]).unwrap(),[Equal,Equal]);
    assert_eq!(pair.compare_distance_nm(5).unwrap(),Equal);
    assert_eq!(pair.get(0).unwrap().compare_nm([5,4]).unwrap(),[Equal,Equal]);
}

#[test]
fn a_window_and_an_empty_lattice_observe_the_original_step_numbers() {
    let map = segment_obstacle_map([p(0,0),p(12,0)],&[gap(6,2)]).unwrap();
    let set = map.feasible(&[AtLeast]).unwrap();
    let view = set.within(Excluded(t(1,3)),Included(t(5,6))).unwrap();
    let steps = view.step_ranges(6).unwrap();
    for (x,k) in [(0,4),(12,5)] {
        let result = steps.nearest_to(p(x,0)).unwrap().unwrap();
        assert_eq!(result.get(0),Some(k..=k));
        assert_eq!(result.step_count(),1);
        assert!(result.pair(9-k).is_none());
    }
    let empty = view.step_ranges(1).unwrap();
    assert!(empty.nearest_to(p(4,1)).unwrap().is_none());
    let state = CancellationState::new();
    state.request_cancel();
    for domain in [&empty,&steps] {
        let e = domain.nearest_to_with_cancel(p(6,0),state.token()).err().unwrap();
        assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}

#[test]
fn a_stationary_path_preserves_all_times_including_both_ends_of_the_full_u32_domain() {
    let map = segment_obstacle_map([p(1,2);2],&[]).unwrap();
    let set = map.feasible(&[]).unwrap();
    let steps = set.step_ranges(u32::MAX).unwrap();
    let result = steps.nearest_to(p(4,6)).unwrap().unwrap();
    assert!(!result.is_empty() && result.contains(u32::MAX));
    assert_eq!(result.step_count(),1u64<<32);
    assert_eq!(result.get(0),Some(0..=u32::MAX));
    assert_eq!(result.pair(u32::MAX).unwrap().compare_distance_nm(5).unwrap(),Equal);
    let steps = set.within(Excluded(t(1,4)),Excluded(t(3,4))).unwrap().step_ranges(8).unwrap();
    let result = steps.nearest_to(p(1,2)).unwrap().unwrap();
    assert_eq!(result.iter().collect::<Vec<_>>(),[3..=5]);
    assert_eq!(result.step_count(),3);
    assert!(result.pair(4).is_some() && result.pair(2).is_none());
}

#[test]
fn halfway_between_the_central_steps_on_the_longest_diagonal_stays_exact() {
    let m = 1_000_000_000;
    let d = u32::MAX;
    let map = segment_obstacle_map([p(-m,-m),p(m,m)],&[]).unwrap();
    let steps = map.feasible(&[]).unwrap().step_ranges(d).unwrap();
    let tie = steps.nearest_to(p(0,0)).unwrap().unwrap();
    assert_eq!(tie.get(0),Some(d/2..=d/2+1));
    assert_eq!(tie.step_count(),2);
    for (k,order) in [(d/2,Less),(d/2+1,Greater)] {
        let pair = tie.pair(k).unwrap();
        assert_eq!(pair.source().compare_nm([0,0]).unwrap(),[order,order]);
        assert_eq!(pair.compare_distance_nm(1).unwrap(),Less);
    }
    for (x,k) in [(m,d),(-m,0)] {
        let result = steps.nearest_to(p(x,x)).unwrap().unwrap();
        assert_eq!(result.get(0),Some(k..=k));
        assert_eq!(result.pair(k).unwrap().compare_distance_nm(0).unwrap(),Equal);
    }
}

#[test]
fn small_integer_squared_distances_recover_all_winners_in_both_directions() {
    // 逐步计算原坐标差平方和。跳过的编号直接用同一尺度的净距条件决定。
    let targets = [gap(-3,2),gap(2,3),gap(6,1)];
    for (a,b) in [(-8,8),(8,-8)] {
        let map = segment_obstacle_map([p(a,1),p(b,1)],&targets).unwrap();
        let set = map.feasible(&[AtLeast,StrictlyGreater,StrictlyGreater]).unwrap();
        for d in 1..=21u32 {
            let steps = set.step_ranges(d).unwrap();
            let den = i64::from(d);
            let x = |k: u32| i64::from(a)*den + i64::from(b-a)*i64::from(k);
            let square = |k,c: i64| (x(k)-c*den).pow(2) + den.pow(2);
            for h in -10..=10 {
                let candidates = (0..=d).filter(|&k| square(k,-3) >= (2*den).pow(2)
                    && square(k,2) > (3*den).pow(2) && square(k,6) > den.pow(2));
                let dist = |k| square(k,i64::from(h));
                let best = candidates.clone().map(dist).min().unwrap();
                let expected = candidates.filter(|&k| dist(k) == best).collect::<Vec<_>>();
                let result = steps.nearest_to(p(h,0)).unwrap().unwrap();
                assert_eq!(result.iter().flatten().collect::<Vec<_>>(),expected);
            }
        }
    }
}
