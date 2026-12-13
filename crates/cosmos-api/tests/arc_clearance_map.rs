use core::cmp::Ordering::{Equal, Greater};
use cosmos_api::{
    ArcDirection::Counterclockwise, ClearanceRule::{AtLeast, StrictlyGreater}, ClearanceTarget,
    DirectedFragment::{Arc, Segment}, arc_clearance_map as map,
};

#[test]
fn one_tangent_across_two_charts_splits_only_the_strict_solution() {
    let arc = Arc { start: [1, 0], end: [-1, 0], center: [0, 0], direction: Counterclockwise };
    let target = ClearanceTarget {
        fragment: Segment { start: [-2, 2], end: [2, 2] }, threshold_nm: 1,
    };
    let result = map(arc, &[target, target]).unwrap();
    assert_eq!(result.len(), 3);
    let seam = result.get(1).unwrap();
    assert_eq!(seam.parameter().chart_index(), 0);
    assert_eq!(seam.parameter().compare_ratio(1, 1).unwrap(), Equal);
    assert_eq!(seam.at().equal(), 2);
    assert_eq!(seam.after().unwrap().minimum_margin(), Some(Greater));
    assert_eq!(seam.changes().map(|row| row.index).collect::<Vec<_>>(), [0, 1]);
    let strict = result.feasible(&[StrictlyGreater, AtLeast]).unwrap();
    assert_eq!(strict.len(), 2);
    let (left, right) = (strict.get(0).unwrap(), strict.get(1).unwrap());
    assert!(left.includes_lower() && !left.includes_upper());
    assert!(!right.includes_lower() && right.includes_upper());
    assert_eq!(left.upper().compare(right.lower()).unwrap(), Equal);
    let all = result.feasible(&[AtLeast, AtLeast]).unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all.get(0).unwrap().upper().chart_index(), 1);
}

#[test]
fn different_equations_meet_at_one_isolated_admissible_point() {
    use core::cmp::Ordering::Less;
    let path = Arc { start: [5, 0], end: [0, 5], center: [0, 0], direction: Counterclockwise };
    // 到第一条线的距离至多 5，等号仅在 (3,4)。第二条线也恰在此处穿过源弧。
    let cap = ClearanceTarget {
        fragment: Segment { start: [-8, 6], end: [8, -6] }, threshold_nm: 5,
    };
    let cross = ClearanceTarget {
        fragment: Segment { start: [-5, 0], end: [5, 5] }, threshold_nm: 0,
    };
    let a = map(path, &[cap, cross]).unwrap();
    let b = map(path, &[cross, cap]).unwrap();
    assert_eq!((a.len(), b.len()), (3, 3));
    let event = a.get(1).unwrap();
    assert_eq!(event.at().equal(), 2);
    assert_eq!(event.after().unwrap().minimum_margin(), Some(Less));
    let t = event.parameter();
    let other = b.get(1).unwrap().parameter();
    assert_ne!(t.parts().branch, other.parts().branch);
    assert_eq!(t.compare(other).unwrap(), Equal);
    let solution = a.feasible(&[AtLeast, AtLeast]).unwrap();
    assert_eq!(solution.len(), 1);
    let point = solution.get(0).unwrap();
    assert!(point.includes_lower() && point.includes_upper());
    assert_eq!(point.lower().compare(point.upper()).unwrap(), Equal);
    assert_eq!(point.lower().compare_ratio(1, 2).unwrap(), Equal);
    assert!(a.feasible(&[AtLeast, StrictlyGreater]).unwrap().is_empty());
}

#[test]
fn two_incommensurate_radii_form_interleaved_sparse_events() {
    let path = Arc { start: [5, 0], end: [0, 5], center: [0, 0], direction: Counterclockwise };
    let targets = [1, 2].map(|y| ClearanceTarget {
        fragment: Arc {
            start: [6, y], end: [4, -y], center: [5, 0], direction: Counterclockwise,
        },
        threshold_nm: 1,
    });
    // 到共同圆心的距离严格增加，阈值边界依次为 √2−1、√5−1、√2+1、√5+1。
    let result = map(path, &targets).unwrap();
    assert_eq!(result.len(), 6);
    assert_eq!(result.target_count(), 2);
    assert!(matches!(result.source(), Arc { start: [5, 0], .. }));
    let mut previous = result.get(0).unwrap().parameter();
    for (i, affected, less) in [(1, 0, 1), (2, 1, 2), (3, 0, 1), (4, 1, 0)] {
        let e = result.get(i).unwrap();
        assert_eq!(e.changes().len(), 1);
        assert_eq!(e.changes().next().unwrap().index, affected);
        assert_eq!(e.at().equal(), 1);
        assert_eq!(e.after().unwrap().less(), less);
        assert_eq!(e.parameter().compare(previous).unwrap(), Greater);
        previous = e.parameter();
    }
    let intervals = result.feasible(&[StrictlyGreater, AtLeast]).unwrap();
    assert_eq!(intervals.len(), 2);
    assert!(!intervals.get(0).unwrap().includes_upper());
    assert!(intervals.get(1).unwrap().includes_lower());
    assert_eq!(intervals.get(0).unwrap().upper().compare(result.get(1).unwrap().parameter()).unwrap(), Equal);
    assert_eq!(intervals.get(1).unwrap().lower().compare(previous).unwrap(), Equal);
}

#[test]
fn empty_targets_bind_the_real_clockwise_tail_and_wide_denominator() {
    use cosmos_api::{ArcDirection::Clockwise, ArcFeasibleInterval};
    let m = 1_000_000_000;
    let major = Arc { start: [5, 0], end: [3, 4], center: [0, 0], direction: Clockwise };
    let tiny = Arc {
        start: [m, m - 1], end: [m - 1, m], center: [-m, -m], direction: Counterclockwise,
    };
    for (path, chart, denominator) in [(major, 3, 3), (tiny, 0, 3_999_999_999u64)] {
        let full: ArcFeasibleInterval = {
            let result = map(path, &[]).unwrap();
            assert_eq!(result.len(), 2);
            for e in result.iter() {
                assert_eq!(e.changes().len(), 0);
                assert_eq!(e.at().minimum_margin(), None);
            }
            let f = result.feasible(&[]).unwrap();
            assert_eq!(f.len(), 1);
            f.get(0).unwrap()
        };
        assert!(full.includes_lower() && full.includes_upper());
        assert_eq!(full.lower().compare_ratio(0, 1).unwrap(), Equal);
        assert_eq!(full.upper().chart_index(), chart);
        assert_eq!(full.upper().compare_ratio(1, denominator).unwrap(), Equal);
        if chart == 0 { assert!(full.upper().parts().b > i128::from(i64::MAX)); }
    }
}

#[test]
fn a_large_threshold_has_two_crossings_across_the_major_arc() {
    use core::cmp::Ordering::Less;
    let m = 1_000_000_000;
    let source = Arc {
        start: [m, m], end: [m, -m], center: [-m, 0], direction: Counterclockwise,
    };
    let targets = [
        ClearanceTarget { fragment: Segment { start: [m, -1], end: [m, 1] }, threshold_nm: 3_000_000_000 },
        ClearanceTarget { fragment: source, threshold_nm: 0 },
    ];
    let result = map(source, &targets).unwrap();
    assert_eq!(result.len(), 4);
    assert_eq!(result.cost().borrowed_bytes, core::mem::size_of_val(&targets) as u64);
    assert!(result.cost().peak_controlled_bytes > result.cost().result_allocation_bytes);
    assert_eq!(result.get(0).unwrap().at().minimum_margin(), Some(Less));
    assert_eq!(result.get(1).unwrap().after().unwrap().minimum_margin(), Some(Equal));
    let solution = result.feasible(&[StrictlyGreater, AtLeast]).unwrap();
    assert_eq!(solution.len(), 1);
    let interval = solution.get(0).unwrap();
    assert!(!interval.includes_lower() && !interval.includes_upper());
    assert!(interval.lower().chart_index() < interval.upper().chart_index());
    assert!(result.feasible(&[AtLeast, StrictlyGreater]).unwrap().is_empty());
}

#[test]
fn invalid_sources_even_when_empty_target_index_and_cancellation() {
    use cosmos_api::{CancellationState, ErrorCode, ErrorStage, arc_clearance_map_with_cancel};
    let path = Arc { start: [5, 0], end: [0, 5], center: [0, 0], direction: Counterclockwise };
    let invalid = Segment { start: [0, 0], end: [0, 0] };
    let line = Segment { start: [0, 0], end: [1, 0] };
    assert_eq!(map(line, &[]).err().unwrap().code, ErrorCode::ContractMismatch);
    let targets = [path, invalid, invalid].map(|fragment| ClearanceTarget { fragment, threshold_nm: 0 });
    let err = map(path, &targets).err().unwrap();
    assert_eq!((err.code, err.input_index), (ErrorCode::ContractMismatch, Some(1)));
    let state = CancellationState::new();
    let result = arc_clearance_map_with_cancel(path, &targets[..1], state.token()).unwrap();
    let bytes = core::mem::size_of_val(&targets[0]) + state.token().borrowed_state_bytes();
    assert_eq!(result.cost().borrowed_bytes, bytes as u64);
    assert_eq!(result.feasible(&[]).err().unwrap().code, ErrorCode::ContractMismatch);
    state.request_cancel();
    let err = arc_clearance_map_with_cancel(invalid, &[], state.token()).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    let err = result.feasible_with_cancel(&[AtLeast], state.token()).err().unwrap();
    assert_eq!(err.code, ErrorCode::Cancelled);
}
