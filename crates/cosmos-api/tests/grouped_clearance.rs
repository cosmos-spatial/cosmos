use core::cmp::Ordering::Equal;
use cosmos_api::{
    ClearanceCondition as Condition, ClearanceTarget, DirectedFragment::Segment, Point, RawPoint32,
    segment_clearance_map,
};

fn point(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn line(start: [i32; 2], end: [i32; 2], threshold_nm: u32) -> ClearanceTarget {
    ClearanceTarget { fragment: Segment { start, end }, threshold_nm }
}

#[test]
fn a_closer_child_suppresses_parent_equality_on_an_open_interval() {
    let source = [point(0, 0), point(8, 0)];
    let targets = [line([0, 2], [8, 2], 2), line([4, -1], [4, 1], 2)];
    let map = segment_clearance_map(source, &targets).unwrap();
    // 第一段全程等号。第二段仅在 2<x<6 更近，父目标的等号在两侧各成一段。
    let solution = map.feasible_by_group(&[0, 0], &[Condition::Equal]).unwrap();
    assert_eq!(solution.len(), 2);
    let a = solution.get(0).unwrap();
    let b = solution.get(1).unwrap();
    assert_eq!(a.upper().compare_ratio(1, 4).unwrap(), Equal);
    assert_eq!(b.lower().compare_ratio(3, 4).unwrap(), Equal);
    assert!(a.includes_upper() && b.includes_lower());
    assert_eq!(a.steps(8).unwrap(), Some(0..=2));
    assert_eq!(b.steps(8).unwrap(), Some(6..=8));
}

#[test]
fn all_six_conditions_distinguish_the_point_from_its_neighbors() {
    let path = [point(0, 0), point(8, 0)];
    let targets = [line([2, 1], [6, 1], 1), line([4, -1], [4, 1], 1)];
    let map = segment_clearance_map(path, &targets).unwrap();
    let check = |condition, expected: &[(u32, u32, bool, bool)]| {
        let solution = map.feasible_by_group(&[0, 0], &[condition]).unwrap();
        assert_eq!(solution.len(), expected.len(), "{condition:?}");
        for (r, &(a, b, left, right)) in solution.iter().zip(expected) {
            assert_eq!(r.lower().compare_ratio(a, 8).unwrap(), Equal);
            assert_eq!(r.upper().compare_ratio(b, 8).unwrap(), Equal);
            assert_eq!((r.includes_lower(), r.includes_upper()), (left, right));
        }
    };
    check(Condition::StrictlyLess, &[(3, 5, false, false)]);
    check(Condition::AtMost, &[(2, 6, true, true)]);
    check(Condition::Equal, &[(2, 3, true, true), (5, 6, true, true)]);
    check(Condition::NotEqual, &[(0, 2, true, false), (3, 5, false, false), (6, 8, false, true)]);
    check(Condition::AtLeast, &[(0, 3, true, true), (5, 8, true, true)]);
    check(Condition::StrictlyGreater, &[(0, 2, true, false), (6, 8, false, true)]);
}

#[test]
fn a_shorter_nested_run_cannot_overwrite_the_long_one() {
    let path = [point(0, 0), point(10, 0)];
    let targets = [line([1, 1], [9, 1], 1), line([3, 1], [4, 1], 1), line([6, -2], [6, 2], 1)];
    let map = segment_clearance_map(path, &targets).unwrap();
    let result = map.feasible_by_group(&[0, 0, 0], &[Condition::Equal]).unwrap();
    assert_eq!(result.len(), 2);
    for (r, (a, b)) in result.iter().zip([(1, 5), (7, 9)]) {
        assert_eq!(r.lower().compare_ratio(a, 10).unwrap(), Equal);
        assert_eq!(r.upper().compare_ratio(b, 10).unwrap(), Equal);
        assert!(r.includes_lower() && r.includes_upper());
    }
}

#[test]
fn simultaneous_handoff_and_noncontiguous_members_bind_one_position() {
    let path = [point(0, 0), point(8, 0)];
    let targets = [
        line([0, 0], [4, 0], 0), line([4, -1], [4, 1], 0), line([4, 0], [8, 0], 0),
    ];
    let map = segment_clearance_map(path, &targets).unwrap();
    let only = {
        let groups = [1, 0, 1];
        let conditions = [Condition::Equal, Condition::Equal];
        map.feasible_by_group(&groups, &conditions).unwrap()
    };
    assert_eq!(only.len(), 1);
    let r = only.get(0).unwrap();
    assert_eq!(r.lower().compare_ratio(1, 2).unwrap(), Equal);
    assert_eq!(r.upper().compare(r.lower()).unwrap(), Equal);
    assert!(r.includes_lower() && r.includes_upper());
    let impossible = map.feasible_by_group(&[1, 0, 1], &[Condition::Equal, Condition::NotEqual]).unwrap();
    assert!(impossible.is_empty());

    let far = [line([1, -1], [1, 1], 1), line([7, -1], [7, 1], 1)];
    let split = segment_clearance_map(path, &far).unwrap();
    let neither = split.feasible_by_group(&[0, 1], &[Condition::AtMost; 2]).unwrap();
    assert!(neither.is_empty());
    let either = split.feasible_by_group(&[0, 0], &[Condition::AtMost]).unwrap();
    assert_eq!(either.len(), 2);
}

#[test]
fn differing_thresholds_compare_margin_even_at_an_arc_seam() {
    use cosmos_api::{ArcDirection::Counterclockwise, DirectedFragment::Arc, arc_clearance_map};
    let path = Arc { start: [1, 0], end: [-1, 0], center: [0, 0], direction: Counterclockwise };
    // 第一段距最高点 1，裕量为 1。第二段距最高点 3，裕量却为 0。
    let targets = [line([-2, 2], [2, 2], 0), line([-2, 4], [2, 4], 3)];
    let map = arc_clearance_map(path, &targets).unwrap();
    let only = map.feasible_by_group(&[0, 0], &[Condition::Equal]).unwrap();
    assert_eq!(only.len(), 1);
    let p = only.get(0).unwrap();
    assert_eq!(p.lower().chart_index(), 0);
    assert_eq!(p.lower().compare_ratio(1, 1).unwrap(), Equal);
    assert_eq!(p.lower().compare(p.upper()).unwrap(), Equal);
    let separated = map.feasible_by_group(&[0, 0], &[Condition::NotEqual]).unwrap();
    assert_eq!(separated.len(), 2);
    assert!(!separated.get(0).unwrap().includes_upper());
    assert!(!separated.get(1).unwrap().includes_lower());
    assert_eq!(separated.get(1).unwrap().upper().chart_index(), 1);
}

#[test]
fn empty_domain_of_rules_invalid_membership_and_entry_cancellation() {
    use cosmos_api::{CancellationState, ErrorCode, ErrorStage};
    let path = [point(0, 0), point(2, 0)];
    let empty = segment_clearance_map(path, &[]).unwrap();
    let full = empty.feasible_by_group(&[], &[]).unwrap();
    assert_eq!(full.len(), 1);
    assert_eq!(full.get(0).unwrap().steps(3).unwrap(), Some(0..=3));
    let map = segment_clearance_map(path, &[line([0, 0], [1, 0], 0); 3]).unwrap();
    for (membership, count, index) in [
        (&[0, 0][..], 1, None), (&[0, 0, 0], 2, None),
        (&[0, 3, 4], 2, Some(1)), (&[0, 1, 2], 0, Some(0)),
    ] {
        let err = map.feasible_by_group(membership, &[Condition::AtMost; 2][..count]).err().unwrap();
        assert_eq!(err.code, ErrorCode::ContractMismatch);
        assert_eq!(err.stage, Some(ErrorStage::InputValidation));
        assert_eq!(err.input_index, index);
    }
    let state = CancellationState::new();
    state.request_cancel();
    let err = map.feasible_by_group_with_cancel(&[], &[], state.token()).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}
