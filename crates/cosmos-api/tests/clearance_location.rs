use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    ArcClearanceParameter, ArcDirection::Counterclockwise, CircleTraversal, ClearanceObstacle,
    ClearanceParameter, ClearanceSupport::{Fragment, Point as TargetPoint}, DirectedFragment::{Arc, Segment},
    ErrorCode, Point, RawPoint32, arc_obstacle_map, circle_obstacle_map, segment_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn ratio(n: u32, d: u32) -> ClearanceParameter { ClearanceParameter::from_ratio(n, d).unwrap() }

fn chart(i: u8, n: u64, d: u64) -> ArcClearanceParameter {
    ArcClearanceParameter::from_chart_ratio(i, n, d).unwrap()
}

fn at(x: i32, y: i32, threshold_nm: u32) -> ClearanceObstacle {
    ClearanceObstacle { support: TargetPoint(p(x, y)), threshold_nm }
}

#[test]
fn a_shared_handoff_has_its_own_values_and_unchanged_targets_keep_their_ids() {
    let half = |x| ClearanceObstacle {
        support: Fragment(Segment { start: [x, 0], end: [x + 2, 0] }), threshold_nm: 0,
    };
    let targets = [half(0), at(2, 1, 4), half(2), half(0), at(1, 4, 0)];
    let map = segment_obstacle_map([p(0, 0), p(4, 0)], &targets).unwrap();
    assert_eq!(map.len(), 3);
    for (t, index, event, expected) in [
        (ratio(0, 1), 0, true, [Equal, Less, Greater, Equal, Greater]),
        (ratio(1, 4), 0, false, [Equal, Less, Greater, Equal, Greater]),
        (ratio(7, 14), 1, true, [Equal, Less, Equal, Equal, Greater]),
        (ratio(3, 4), 1, false, [Greater, Less, Equal, Greater, Greater]),
        (ratio(1, 1), 2, true, [Greater, Less, Equal, Greater, Greater]),
    ] {
        let position = map.locate(t).unwrap();
        assert_eq!((position.group_index(), position.is_event()), (index, event));
        assert_eq!(position.parameter().compare(t).unwrap(), Equal);
        assert_eq!(position.counts().less(), 1);
        assert_eq!(position.counts().equal(), expected.iter().filter(|&&x| x == Equal).count() as u32);
        let states = position.states().unwrap();
        assert_eq!(states.len(), targets.len());
        assert_eq!(states.location().group_index(), index);
        for (i, value) in states.iter() {
            assert_eq!(value, expected[i as usize]);
            assert_eq!(states.get(i as usize), Some(value));
        }
        assert_eq!(states.get(targets.len()), None);
    }
}

#[test]
fn a_nonrational_boundary_from_another_map_locates_by_value() {
    let path = [p(0, 0), p(8, 0)];
    // x=4±√3。交换上下方的两个目标，保留不同来源次序和同一对根。
    let above = at(4, 1, 2);
    let below = at(4, -1, 2);
    let other = segment_obstacle_map(path, &[above]).unwrap();
    let root = other.get(1).unwrap().parameter();
    let map = segment_obstacle_map(path, &[at(0, 8, 1), below, above]).unwrap();
    let pos = map.locate(root).unwrap();
    assert!(pos.is_event());
    assert_eq!(pos.counts().equal(), 2);
    let states = pos.states().unwrap();
    assert_eq!(states.iter().collect::<Vec<_>>(), [(0, Greater), (1, Equal), (2, Equal)]);
    let left = map.locate(ratio(1, 4)).unwrap();
    let middle = map.locate(ratio(1, 2)).unwrap();
    assert_eq!((left.is_event(), left.counts().greater()), (false, 3));
    assert_eq!((middle.is_event(), middle.counts().less()), (false, 2));
}

#[test]
fn chart_seams_are_normalized_before_testing_the_actual_end() {
    let arc = Arc { start: [5, 0], end: [3, 4], center: [0, 0], direction: Counterclockwise };
    let short = arc_obstacle_map(arc, &[at(3, 4, 0)]).unwrap();
    let last = short.locate(chart(0, 7, 14)).unwrap();
    assert!(last.is_event());
    assert_eq!(last.counts().equal(), 1);
    assert_eq!(last.parameter().parts().b, 14);
    for q in [chart(0, 2, 3), chart(1, 0, 1), chart(1, 1, 4)] {
        assert_eq!(short.locate(q).err().unwrap().code, ErrorCode::ContractMismatch);
    }
    let quarter = Arc { start: [5, 0], end: [0, 5], center: [0, 0], direction: Counterclockwise };
    let map = arc_obstacle_map(quarter, &[]).unwrap();
    let seam = chart(1, 0, u64::MAX);
    assert_eq!(seam.chart_index(), 0);
    assert_eq!(map.locate(seam).unwrap().group_index(), 1);
    assert!(map.locate(chart(0, 1, u64::MAX)).unwrap().states().unwrap().is_empty());
}

#[test]
fn a_lap_keeps_both_instants_and_may_have_a_seam_inside_an_open_cell() {
    let path = CircleTraversal { center: p(0, 0), start: p(5, 0), direction: Counterclockwise };
    let map = circle_obstacle_map(path, &[at(5,0,0), at(0,6,1)]).unwrap();
    let first = map.locate(chart(0, 0, 1)).unwrap();
    let last = map.locate(chart(3, u64::MAX, u64::MAX)).unwrap();
    assert_eq!((first.group_index(), last.group_index()), (0, 2));
    assert!(first.is_event() && last.is_event());
    assert_eq!(first.counts(), last.counts());
    let seam = map.locate(chart(1, 0, 1)).unwrap();
    assert!(seam.is_event());
    assert_eq!(seam.states().unwrap().get(1), Some(Equal));
    let skipped = map.locate(chart(2, 0, 1)).unwrap();
    assert!(!skipped.is_event());
    assert_eq!((skipped.group_index(), skipped.counts().greater()), (1, 2));
    assert!(skipped.states().unwrap().iter().all(|(_, state)| state == Greater));
}

#[test]
fn coordinate_validation_and_cancellation_do_not_create_empty_answers() {
    use cosmos_api::{CancellationState, ErrorStage};
    for (n,d) in [(0,0), (2,1)] {
        assert_eq!(ClearanceParameter::from_ratio(n,d).unwrap_err().code, ErrorCode::ContractMismatch);
    }
    for (i,n,d) in [(4,0,1), (0,0,0), (1,2,1)] {
        assert_eq!(ArcClearanceParameter::from_chart_ratio(i,n,d).unwrap_err().code, ErrorCode::ContractMismatch);
    }
    let map = segment_obstacle_map([p(0,0); 2], &[]).unwrap();
    let x = ratio(1, 2);
    assert_eq!(x.compare_ratio(2, 1).unwrap(), Less);
    let pos = map.locate(x).unwrap();
    assert!(!pos.is_event());
    assert_eq!(pos.counts().minimum_margin(), None);
    assert!(pos.states().unwrap().is_empty());
    let cancel = CancellationState::new();
    cancel.request_cancel();
    for error in [
        map.locate_with_cancel(x, cancel.token()).err().unwrap(),
        pos.states_with_cancel(cancel.token()).err().unwrap(),
    ] {
        assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    }
}
