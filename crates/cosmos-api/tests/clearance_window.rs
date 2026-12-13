use core::{cmp::Ordering::{Equal, Greater, Less}, ops::Bound::{Excluded, Included, Unbounded}};
use cosmos_api::{
    ArcClearanceParameter, ArcDirection::Counterclockwise, CircleTraversal,
    ClearanceCondition, ClearanceObstacle, ClearanceParameter,
    ClearanceRule::{AtLeast, StrictlyGreater}, ClearanceSupport,
    DirectedFragment::{Arc, Segment}, Point, RawPoint32,
    arc_obstacle_map, circle_obstacle_map, segment_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }
fn t(n: u32, d: u32) -> ClearanceParameter { ClearanceParameter::from_ratio(n,d).unwrap() }

#[test]
fn two_interior_cuts_apply_to_the_same_component_without_reparametrizing_steps() {
    let map = segment_obstacle_map([p(0,0),p(8,0)], &[]).unwrap();
    let all = map.feasible(&[]).unwrap();
    let window = all.within(Excluded(t(1,4)), Included(t(3,4))).unwrap();
    assert_eq!(window.len(), 1);
    assert_eq!(window.get(0).unwrap().steps(8).unwrap(), Some(3..=6));
    assert!(window.get(1).is_none() && window.get(usize::MAX).is_none());
    let Some(Excluded(lo)) = window.infimum() else { panic!("下界必须开"); };
    let Some(Included(hi)) = window.supremum() else { panic!("上界必须闭"); };
    assert_eq!(lo.compare(t(1,4)).unwrap(), Equal);
    assert_eq!(hi.compare(t(3,4)).unwrap(), Equal);
    let only = all.within(Included(t(3,8)),Included(t(6,16))).unwrap();
    assert_eq!(only.get(0).unwrap().steps(8).unwrap(), Some(3..=3));
    for empty in [
        all.within(Excluded(t(3,8)),Included(t(3,8))).unwrap(),
        all.within(Included(t(3,8)),Excluded(t(6,16))).unwrap(),
    ] {
        assert!(empty.is_empty() && empty.infimum().is_none() && empty.supremum().is_none());
    }
}

#[test]
fn one_map_retains_all_four_solutions_and_tied_witnesses_at_the_quartic_limit() {
    let arc = ClearanceSupport::Fragment(Arc {
        center: [0,0], start: [1,-1], end: [1,1], direction: Counterclockwise,
    });
    let top = ClearanceSupport::Fragment(Segment { start: [0,2], end: [4,2] });
    let supports = [arc, top];
    let targets = supports.map(|support| ClearanceObstacle { support, threshold_nm: 1 });
    let map = segment_obstacle_map([p(0,1), p(4,1)], &targets).unwrap();
    let closed = map.feasible(&[AtLeast, AtLeast]).unwrap();
    assert_eq!(closed.len(), 2);
    let Some(Included(zero)) = closed.infimum() else { panic!("孤立点应达到最小值"); };
    assert_eq!(zero.compare(t(0,1)).unwrap(), Equal);
    let from_one = closed.within(Included(t(1,4)),Unbounded).unwrap();
    let Some(Included(alpha)) = from_one.infimum() else { panic!("非有理下界应取得"); };
    // x=4t，α=√(2+2√2)。保持原行程的等分编号。
    assert_eq!(alpha.compare(t(1,2)).unwrap(), Greater);
    assert_eq!(alpha.compare(t(3,4)).unwrap(), Less);
    let strict = map.feasible(&[StrictlyGreater, AtLeast]).unwrap();
    let open = strict.within(Included(t(1,4)),Unbounded).unwrap();
    let Some(Excluded(limit)) = open.infimum() else { panic!("严格下界不能作为解"); };
    assert_eq!(limit.compare(alpha).unwrap(), Equal);
    assert_eq!(open.get(0).unwrap().steps(4).unwrap(), Some(3..=4));
    assert!(strict.within(Included(alpha),Included(alpha)).unwrap().is_empty());
    assert_eq!(closed.within(Included(alpha),Included(alpha)).unwrap().len(), 1);
    let empty = map.feasible(&[StrictlyGreater,StrictlyGreater]).unwrap();
    assert!(empty.infimum().is_none() && empty.supremum().is_none());
    assert!(empty.within(Unbounded,Unbounded).unwrap().is_empty());

    for param in [zero,alpha] {
        let position = map.locate(param).unwrap();
        let states = position.states().unwrap();
        assert_eq!((states.get(0),states.get(1)), (Some(Equal), Some(Equal)));
        let nearest = position.point().nearest_among(&supports).unwrap().unwrap();
        assert_eq!(nearest.len(), 2);
        for (_,feet) in nearest.iter() {
            assert_eq!(feet.compare_distance_nm(1).unwrap(), Equal);
            assert_eq!(feet.finite_count(), Some(1));
        }
    }
}

#[test]
fn two_open_sides_of_a_hole_do_not_merge_and_middle_runs_are_untouched() {
    let targets = [2,4,6].map(|x| ClearanceObstacle {
        support: ClearanceSupport::Point(p(x,0)), threshold_nm: 0,
    });
    let map = segment_obstacle_map([p(0,0),p(8,0)], &targets).unwrap();
    let all = map.feasible_by_group(&[0,0,0], &[ClearanceCondition::StrictlyGreater]).unwrap();
    let window = all.within(Included(t(1,8)),Excluded(t(7,8))).unwrap();
    let steps = window.iter().map(|interval| interval.steps(16).unwrap()).collect::<Vec<_>>();
    assert_eq!(steps, [Some(2..=3),Some(5..=7),Some(9..=11),Some(13..=13)]);
    let hole = t(1,2);
    assert!(all.within(Included(hole),Included(hole)).unwrap().is_empty());
    let around = all.within(Included(t(1,4)),Included(t(3,4))).unwrap();
    assert_eq!(around.len(), 2);
    assert!(matches!(around.infimum(), Some(Excluded(_))));
    assert!(matches!(around.supremum(), Some(Excluded(_))));
    let only_holes = map.feasible_by_group(&[0,0,0], &[ClearanceCondition::Equal]).unwrap();
    let one = only_holes.within(Excluded(t(1,4)),Excluded(t(3,4))).unwrap();
    assert_eq!(one.len(), 1);
    assert_eq!(one.get(0).unwrap().steps(8).unwrap(), Some(4..=4));
    assert!(only_holes.within(Unbounded,Excluded(t(1,4))).unwrap().is_empty());
    assert!(only_holes.within(Excluded(t(3,4)),Unbounded).unwrap().is_empty());
}

#[test]
fn chart_seams_are_single_limits_and_a_lap_keeps_distinct_end_times() {
    let arc = Arc { center: [0,0], start: [5,0], end: [3,4], direction: Counterclockwise };
    let short = arc_obstacle_map(arc, &[]).unwrap();
    let short_set = short.feasible(&[]).unwrap();
    let chart = |i,n,d| ArcClearanceParameter::from_chart_ratio(i,n,d).unwrap();
    let tail = chart(0,1,2);
    let one = short_set.within(Included(tail),Unbounded).unwrap();
    assert_eq!(one.len(), 1);
    assert_eq!(one.get(0).unwrap().upper().compare(tail).unwrap(), Equal);
    assert!(short_set.within(Excluded(tail),Unbounded).unwrap().is_empty());
    let outside = short_set.within(Unbounded,Included(chart(0,3,4))).err().unwrap();
    assert_eq!(outside.code, cosmos_api::ErrorCode::ContractMismatch);

    let path = CircleTraversal { center: p(0,0), start: p(5,0), direction: Counterclockwise };
    let lap = circle_obstacle_map(path, &[]).unwrap();
    let set = lap.feasible(&[]).unwrap();
    let seam = set.within(Included(chart(0,1,1)),Included(chart(1,0,1))).unwrap();
    assert_eq!(seam.len(), 1);
    assert_eq!(seam.get(0).unwrap().lower().chart_index(), 0);
    let Some(Included(start)) = set.infimum() else { panic!("出发时刻应可达"); };
    let Some(Included(finish)) = set.supremum() else { panic!("返回时刻应可达"); };
    assert_eq!(start.compare(finish).unwrap(), Less);
    let err = set.within(Included(finish),Included(start)).err().unwrap();
    assert_eq!(err.code, cosmos_api::ErrorCode::ContractMismatch);
}

#[test]
fn invalid_ranges_are_checked_even_if_the_solution_is_empty() {
    use cosmos_api::{CancellationState, ErrorCode, ErrorStage};
    let blocker = ClearanceObstacle { support: ClearanceSupport::Point(p(0,0)), threshold_nm: 5 };
    let map = segment_obstacle_map([p(0,0),p(2,0)], &[blocker]).unwrap();
    let set = map.feasible(&[AtLeast]).unwrap();
    assert!(set.is_empty());
    let low = Included(t(1,1));
    let high = Excluded(t(0,1));
    let err = set.within(low,high).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::ContractMismatch,Some(ErrorStage::InputValidation)));
    let token = CancellationState::new();
    token.request_cancel();
    let err = set.within_with_cancel(low,high,token.token()).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}
