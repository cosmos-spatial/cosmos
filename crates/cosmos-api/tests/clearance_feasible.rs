use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    ArcDirection, ClearanceRule::{AtLeast, StrictlyGreater}, ClearanceTarget,
    DirectedFragment::{Arc, Segment}, Point, RawPoint32, segment_clearance_map,
};

fn point(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn example() -> [ClearanceTarget; 2] {
    [
        ClearanceTarget {
            fragment: Arc { start: [1, -1], end: [1, 1], center: [0, 0], direction: ArcDirection::Counterclockwise },
            threshold_nm: 1,
        },
        ClearanceTarget {
            fragment: Segment { start: [0, 2], end: [4, 2] },
            threshold_nm: 1,
        },
    ]
}

#[test]
fn exact_quartic_optimum_open_infimum_and_integer_steps() {
    let full = segment_clearance_map([point(0, 1), point(4, 1)], &example()).unwrap();
    let all = full.feasible(&[AtLeast, AtLeast]).unwrap();
    assert_eq!(all.len(), 2);
    let isolated = all.get(0).unwrap();
    assert!(isolated.includes_lower() && isolated.includes_upper());
    assert_eq!(isolated.lower().compare_ratio(0, 1).unwrap(), Equal);
    assert_eq!(isolated.upper().compare(isolated.lower()).unwrap(), Equal);
    assert_eq!(isolated.steps(4).unwrap(), Some(0..=0));
    assert_eq!(all.get(1).unwrap().steps(4).unwrap(), Some(3..=4));

    // x=1+3t，α=√(2+2√2)。两种规则有相同下确界，只有第一种取得它。
    let map = segment_clearance_map([point(1, 1), point(4, 1)], &example()).unwrap();
    let closed = map.feasible(&[AtLeast, AtLeast]).unwrap();
    let strict = map.feasible(&[StrictlyGreater, AtLeast]).unwrap();
    assert_eq!((closed.len(), strict.len()), (1, 1));
    let a = closed.get(0).unwrap();
    let b = strict.get(0).unwrap();
    assert!(a.includes_lower() && !b.includes_lower());
    assert!(a.includes_upper() && b.includes_upper());
    assert_eq!(a.lower().compare(b.lower()).unwrap(), Equal);
    assert_eq!(b.lower().compare_ratio(1, 3).unwrap(), Greater);
    assert_eq!(b.lower().compare_ratio(2, 3).unwrap(), Less);
    assert_eq!(b.upper().compare_ratio(1, 1).unwrap(), Equal);
    assert_eq!(b.steps(3).unwrap(), Some(2..=3));
    assert!(map.feasible(&[StrictlyGreater, StrictlyGreater]).unwrap().is_empty());
    assert!(map.feasible(&[AtLeast, StrictlyGreater]).unwrap().is_empty());
}

#[test]
fn an_excluded_contact_separates_components_without_rounding() {
    let target = ClearanceTarget {
        fragment: Segment { start: [1, -1], end: [1, 1] },
        threshold_nm: 0,
    };
    let map = segment_clearance_map([point(0, 0), point(2, 0)], &[target]).unwrap();
    let strict = map.feasible(&[StrictlyGreater]).unwrap();
    assert_eq!(strict.len(), 2);
    let left = strict.get(0).unwrap();
    let right = strict.get(1).unwrap();
    assert_eq!(left.upper().compare(right.lower()).unwrap(), Equal);
    assert!(!left.includes_upper() && !right.includes_lower());
    assert_eq!(left.steps(2).unwrap(), Some(0..=0));
    assert_eq!(right.steps(2).unwrap(), Some(2..=2));
    assert_eq!(right.steps(u32::MAX).unwrap(), Some(2_147_483_648..=u32::MAX));
    let closed = map.feasible(&[AtLeast]).unwrap();
    assert_eq!(closed.len(), 1);
    assert_eq!(closed.get(0).unwrap().steps(u32::MAX).unwrap(), Some(0..=u32::MAX));
}

#[test]
fn shared_parameter_is_required_and_a_narrow_open_interval_can_miss_every_step() {
    let block = |x, s| ClearanceTarget {
        fragment: Segment { start: [x, -1], end: [x, 1] },
        threshold_nm: s,
    };
    let source = [point(0, 0), point(3, 0)];
    // 两规则单独可行，但 x≥2 和 x≤1 不能用不同的 x 同时满足。
    let map = segment_clearance_map(source, &[block(0, 2), block(3, 2)]).unwrap();
    assert!(map.feasible(&[AtLeast, AtLeast]).unwrap().is_empty());
    let map = segment_clearance_map(source, &[block(0, 1), block(3, 1)]).unwrap();
    let set = map.feasible(&[StrictlyGreater, StrictlyGreater]).unwrap();
    assert_eq!(set.len(), 1);
    let inside = set.get(0).unwrap();
    assert!(!inside.includes_lower() && !inside.includes_upper());
    assert_eq!(inside.steps(3).unwrap(), None);
    assert_eq!(inside.steps(6).unwrap(), Some(3..=3));
}

#[test]
fn empty_conjunction_preserves_the_domain_and_errors_remain_separate() {
    use cosmos_api::{CancellationState, ErrorCode, ErrorStage};
    let map = segment_clearance_map([point(3, 2); 2], &[]).unwrap();
    let interval = {
        let feasible = map.feasible(&[]).unwrap();
        assert!(feasible.get(usize::MAX).is_none());
        assert_eq!(feasible.iter().len(), 1);
        feasible.get(0).unwrap()
    };
    assert_eq!(interval.steps(1).unwrap(), Some(0..=1));
    assert_eq!(interval.steps(0).unwrap_err().code, ErrorCode::ContractMismatch);
    assert_eq!(map.feasible(&[AtLeast]).err().unwrap().code, ErrorCode::ContractMismatch);
    let stop = CancellationState::new();
    stop.request_cancel();
    let error = map.feasible_with_cancel(&[AtLeast], stop.token()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    assert_eq!(interval.steps_with_cancel(0, stop.token()).unwrap_err().code, ErrorCode::Cancelled);
    drop(map);
    assert_eq!(interval.steps(2).unwrap(), Some(0..=2));
}

#[test]
fn rule_indices_follow_sources_across_unrelated_events() {
    let targets = [
        ClearanceTarget { fragment: Segment { start: [1, 0], end: [3, 0] }, threshold_nm: 0 },
        ClearanceTarget { fragment: Segment { start: [2, -1], end: [2, 1] }, threshold_nm: 0 },
    ];
    let map = segment_clearance_map([point(0, 0), point(4, 0)], &targets).unwrap();
    // x=2 处只列第二个来源，第一个来源跨越此点的等号必须继续生效。
    let blocked = map.feasible(&[StrictlyGreater, AtLeast]).unwrap();
    let split = map.feasible(&[AtLeast, StrictlyGreater]).unwrap();
    let steps = |set: &cosmos_api::FeasibleParameters<'_>| {
        set.iter().flat_map(|interval| interval.steps(4).unwrap().unwrap()).collect::<Vec<_>>()
    };
    assert_eq!(steps(&blocked), [0, 4]);
    assert_eq!(steps(&split), [0, 1, 3, 4]);
}
