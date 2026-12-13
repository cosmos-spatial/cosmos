use core::ops::Bound::{Excluded, Included, Unbounded};
use cosmos_api::{
    ClearanceCondition, ClearanceObstacle, ClearanceParameter, ClearanceRule::{AtLeast, StrictlyGreater},
    ClearanceSupport, Point, RawPoint32, segment_obstacle_map,
};

fn p(x: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,0)).unwrap() }

fn hole(x: i32) -> ClearanceObstacle {
    ClearanceObstacle { support: ClearanceSupport::Point(p(x)), threshold_nm: 0 }
}

fn t(n: u32, d: u32) -> ClearanceParameter { ClearanceParameter::from_ratio(n,d).unwrap() }

#[test]
fn a_continuous_hole_between_steps_does_not_split_an_integer_run() {
    let map = segment_obstacle_map([p(0),p(4)], &[hole(2)]).unwrap();
    let set = map.feasible(&[StrictlyGreater]).unwrap();
    assert_eq!(set.len(), 2);
    let odd = set.step_ranges(3).unwrap();
    assert_eq!(odd.len(), 1);
    assert_eq!(odd.get(0), Some(0..=3));
    assert_eq!(odd.step_count(), 4);
    let even = set.step_ranges(4).unwrap();
    assert_eq!(even.iter().collect::<Vec<_>>(), [0..=1,3..=4]);
    assert_eq!(even.step_count(), 4);
    assert!(!even.contains(2) && even.contains(1) && even.contains(3));
}

#[test]
fn full_width_has_one_more_parameter_than_divisions_even_on_a_stationary_path() {
    let q = u32::MAX;
    let runs = {
        let map = segment_obstacle_map([p(8);2], &[]).unwrap();
        let set = map.feasible(&[]).unwrap();
        let view = set.within(Unbounded, Unbounded).unwrap();
        view.step_ranges(q).unwrap()
    };
    assert_eq!((runs.divisions(),runs.len()), (q,1));
    assert_eq!(runs.step_count(), 1u64 << 32);
    assert_eq!((runs.first_step(),runs.last_step()), (Some(0),Some(q)));
    assert!(runs.contains(0) && runs.contains(q) && runs.contains(1<<31));
    assert_eq!(runs.get(0), Some(0..=q));
    assert!(runs.get(usize::MAX).is_none());

    let map = segment_obstacle_map([p(0),p(2)], &[hole(1)]).unwrap();
    let merged = map.feasible(&[StrictlyGreater]).unwrap().step_ranges(q).unwrap();
    assert_eq!(merged.get(0), Some(0..=q));
    assert_eq!(merged.step_count(), 1u64 << 32);
}

#[test]
fn isolated_hits_empty_lattices_and_truncated_views_keep_original_numbering() {
    let map = segment_obstacle_map([p(0),p(8)], &[hole(0),hole(2),hole(3),hole(8)]).unwrap();
    let exact = map.feasible_by_group(&[0;4], &[ClearanceCondition::Equal]).unwrap();
    let full = exact.step_ranges(8).unwrap();
    assert_eq!(full.iter().collect::<Vec<_>>(), [0..=0,2..=3,8..=8]);
    assert_eq!(full.step_count(), 4);
    assert_eq!(exact.step_ranges(1).unwrap().get(0), Some(0..=1));
    let cut = exact.within(Excluded(t(0,1)),Excluded(t(1,1))).unwrap();
    let inside = cut.step_ranges(8).unwrap();
    assert_eq!(inside.len(), 1);
    assert_eq!((inside.first_step(),inside.last_step()), (Some(2),Some(3)));
    assert_eq!(inside.step_count(), 2);
    let empty = cut.step_ranges(1).unwrap();
    assert!(empty.is_empty() && !empty.contains(0));
    assert_eq!((empty.first_step(),empty.last_step(),empty.step_count()), (None,None,0));
    assert_eq!(empty.iter().count(),0);
    assert_eq!(cut.step_ranges(u32::MAX).unwrap().step_count(),0);
}

#[test]
fn membership_matches_direct_integer_distance_and_window_conditions() {
    let targets = [(2,1),(8,0),(13,2),(17,0)].map(|(x,s)| ClearanceObstacle {
        support: ClearanceSupport::Point(p(x)), threshold_nm: s,
    });
    let map = segment_obstacle_map([p(0),p(20)], &targets).unwrap();
    let set = map.feasible(&[AtLeast,StrictlyGreater,StrictlyGreater,StrictlyGreater]).unwrap();
    let window = set.within(Excluded(t(1,20)), Included(t(19,20))).unwrap();
    for q in [1,2,3,5,10,20,21,60] {
        let all = window.step_ranges(q).unwrap();
        let mut count = 0;
        for k in 0..=q {
            // 将 x=20k/q 直接代入几何条件；不由连续分量或候选计算期望。
            let x = 20*k;
            let expected = x>q && x<=19*q && x.abs_diff(2*q)>=q && x != 8*q
                && x.abs_diff(13*q)>2*q && x != 17*q;
            assert_eq!(all.contains(k),expected, "q={q}, k={k}");
            count += u64::from(expected);
        }
        assert_eq!(all.step_count(),count);
        assert!(!all.contains(q+1));
    }
}

#[test]
fn a_quartic_open_boundary_and_an_isolated_point_are_both_observed() {
    let xy = |x,y| Point::try_from_i32(RawPoint32::new(x,y)).unwrap();
    let arc = cosmos_api::DirectedFragment::Arc {
        start: [1,-1], end: [1,1], center: [0,0], direction: cosmos_api::ArcDirection::Counterclockwise,
    };
    let target = ClearanceObstacle { support: ClearanceSupport::Fragment(arc), threshold_nm: 1 };
    let map = segment_obstacle_map([xy(0,1),xy(4,1)], &[target]).unwrap();
    let closed = map.feasible(&[AtLeast]).unwrap();
    assert_eq!(closed.step_ranges(4).unwrap().iter().collect::<Vec<_>>(), [0..=0,3..=4]);
    let strict = map.feasible(&[StrictlyGreater]).unwrap();
    let clipped = strict.within(Included(t(1,4)),Unbounded).unwrap();
    let answer = clipped.step_ranges(4).unwrap();
    assert_eq!(answer.get(0), Some(3..=4));
    assert!(!answer.contains(2));
}

#[test]
fn an_empty_set_still_rejects_zero_divisions_and_cancelled_queries() {
    use cosmos_api::{CancellationState, ErrorCode, ErrorStage};
    let map = segment_obstacle_map([p(0);2], &[hole(0)]).unwrap();
    let set = map.feasible(&[StrictlyGreater]).unwrap();
    let window = set.within(Unbounded,Unbounded).unwrap();
    assert!(set.step_ranges(1).unwrap().is_empty());
    assert_eq!(window.step_ranges(0).err().unwrap().code, ErrorCode::ContractMismatch);
    let cancel = CancellationState::new();
    cancel.request_cancel();
    for error in [
        window.step_ranges_with_cancel(0,cancel.token()).err().unwrap(),
        set.step_ranges_with_cancel(1,cancel.token()).err().unwrap(),
    ] {
        assert_eq!((error.code,error.stage), (ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
    }
}
