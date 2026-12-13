use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    ClearanceTarget, DirectedFragment::Segment, Point, RawPoint32, segment_clearance_map as map,
};

fn point(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn line(start: [i32; 2], end: [i32; 2], threshold_nm: u32) -> ClearanceTarget {
    ClearanceTarget { fragment: Segment { start, end }, threshold_nm }
}

#[test]
fn equality_of_one_source_does_not_hide_a_strict_violation() {
    let path = [point(0, 0), point(4, 0)];
    let near = line([0, 1], [4, 1], 2);
    let edge = line([0, 2], [4, 2], 2);
    let result = map(path, &[edge, near, edge]).unwrap();
    assert_eq!(result.len(), 2);
    let start = result.get(0).unwrap();
    let counts = start.at();
    assert_eq!(counts.less(), 1);
    assert_eq!(counts.equal(), 2);
    assert_eq!(counts.greater(), 0);
    assert_eq!(counts.minimum_margin(), Some(Less));
    assert_eq!(start.after(), Some(counts));
    let rows: Vec<_> = start.changes().map(|row| (row.index, row.at)).collect();
    assert_eq!(rows, [(0, Equal), (1, Less), (2, Equal)]);
    let end = result.get(1).unwrap();
    assert_eq!(end.at(), counts);
    assert_eq!(end.after(), None);
    assert!(end.changes().all(|row| row.after.is_none()));
}

#[test]
fn point_and_open_intervals_keep_the_shared_endpoint() {
    let path = [point(0, 0), point(2, 0)];
    let targets = [line([0, 0], [1, 0], 0), line([1, 0], [2, 0], 0)];
    let result = map(path, &targets).unwrap();
    assert_eq!(result.len(), 3);
    let middle = result.get(1).unwrap();
    assert_eq!(middle.parameter().compare_ratio(1, 2).unwrap(), Equal);
    assert_eq!(middle.at().equal(), 2);
    assert_eq!(middle.after().unwrap().equal(), 1);
    assert_eq!(middle.at().minimum_margin(), Some(Equal));
    let rows: Vec<_> = middle.changes().map(|r| (r.index, r.at, r.after)).collect();
    assert_eq!(rows, [(0, Equal, Some(Greater)), (1, Equal, Some(Equal))]);
    assert_eq!(result.get(0).unwrap().after().unwrap().equal(), 1);
    assert!(result.iter().all(|item| item.at().minimum_margin() == Some(Equal)));

    // 两个重叠目标的进入和离开分属不同组，未变动的来源必须沿用先前的状态。
    let targets = [line([0, 0], [3, 0], 0), line([1, 0], [4, 0], 0)];
    let result = map([point(0, 0), point(4, 0)], &targets).unwrap();
    assert_eq!(result.len(), 4);
    for (i, id, after) in [(1, 1, 2), (2, 0, 1)] {
        let event = result.get(i).unwrap();
        assert_eq!(event.changes().len(), 1);
        assert_eq!(event.changes().next().unwrap().index, id);
        assert_eq!(event.at().equal(), 2);
        assert_eq!(event.after().unwrap().equal(), after);
    }
}

#[test]
fn distinct_formulas_and_unchanged_sources_share_one_exact_group() {
    use cosmos_api::{ArcDirection, DirectedFragment};
    let arc = ClearanceTarget {
        fragment: DirectedFragment::Arc {
            start: [1, 1], end: [3, 1], center: [2, 1], direction: ArcDirection::Counterclockwise,
        },
        threshold_nm: 0,
    };
    let path = [point(0, 0), point(4, 0)];
    let targets = [
        line([2, -2], [2, 2], 0), arc,
        line([0, 1], [4, 1], 0), line([2, 0], [4, 0], 0),
        line([0, 2], [4, 2], 3),
    ];
    let result = map(path, &targets).unwrap();
    assert_eq!(result.source(), path);
    assert_eq!(result.target_count(), 5);
    assert_eq!(result.len(), 3);
    let middle = result.get(1).unwrap();
    assert_eq!(middle.parameter().compare_ratio(1, 2).unwrap(), Equal);
    let ids: Vec<_> = middle.changes().map(|row| row.index).collect();
    assert_eq!(ids, [0, 1, 3]);
    assert_eq!(middle.at().less(), 1);
    assert_eq!(middle.at().equal(), 3);
    assert_eq!(middle.at().greater(), 1);
    let after = middle.after().unwrap();
    assert_eq!((after.less(), after.equal(), after.greater()), (1, 1, 3));
    assert_eq!(after.minimum_margin(), Some(Less));
    let cost = result.cost();
    assert_eq!(cost.borrowed_bytes, core::mem::size_of_val(&targets) as u64);
    assert!(cost.peak_controlled_bytes >= cost.borrowed_bytes + cost.result_allocation_bytes);
    let cancel = cosmos_api::CancellationState::new();
    let token = cancel.token();
    let cancellable = cosmos_api::segment_clearance_map_with_cancel(path, &targets, token).unwrap();
    assert_eq!(cancellable.cost().borrowed_bytes, cost.borrowed_bytes + token.borrowed_state_bytes() as u64);
}

#[test]
fn empty_family_has_zero_counts_and_no_minimum() {
    let result = map([point(0, 0); 2], &[]).unwrap();
    assert_eq!(result.len(), 2);
    assert_eq!(result.target_count(), 0);
    assert!(result.get(usize::MAX).is_none());
    for (i, event) in result.iter().enumerate() {
        assert_eq!(event.parameter().compare_ratio(i as u32, 1).unwrap(), Equal);
        assert_eq!(event.changes().len(), 0);
        assert_eq!(event.at().minimum_margin(), None);
        assert_eq!(event.after(), (i == 0).then_some(event.at()));
    }
}

#[test]
fn first_bad_original_index_and_entry_cancellation_are_distinct() {
    use cosmos_api::{CancellationState, ErrorCode, ErrorStage, segment_clearance_map_with_cancel};
    let path = [point(0, 0); 2];
    let targets = [
        line([2, 0], [3, 0], 1), line([0, 1], [0, 1], u32::MAX),
        line([0, 0], [i32::MAX, 0], 0),
    ];
    let error = map(path, &targets).err().unwrap();
    assert_eq!((error.code, error.input_index), (ErrorCode::ContractMismatch, Some(1)));
    let state = CancellationState::new();
    state.request_cancel();
    for batch in [&targets[..], &[]] {
        let error = segment_clearance_map_with_cancel(path, batch, state.token()).err().unwrap();
        assert_eq!(error.code, ErrorCode::Cancelled);
        assert_eq!(error.stage, Some(ErrorStage::InputValidation));
        assert_eq!(error.input_index, None);
    }
}

#[test]
fn wide_signed_radical_survives_the_frozen_map() {
    use cosmos_api::{ArcDirection, DirectedFragment, segment_clearance_profile};
    let m = 1_000_000_000;
    let path = [point(-m, -m), point(m, m)];
    let target = ClearanceTarget {
        fragment: DirectedFragment::Arc {
            start: [m, m - 1], end: [m - 1, m], center: [-m, -m],
            direction: ArcDirection::Counterclockwise,
        },
        threshold_nm: 2_828_427_124,
    };
    let direct = segment_clearance_profile(path, target.fragment, target.threshold_nm).unwrap();
    let expected = direct.knots()[1].parameter();
    let result = map(path, &[target, target]).unwrap();
    let cut = result.get(1).unwrap();
    assert_eq!(cut.changes().len(), 2);
    assert_eq!(cut.at().equal(), 2);
    assert_eq!(cut.after().unwrap().less(), 2);
    let actual = cut.parameter();
    assert_eq!(actual.compare(expected).unwrap(), Equal);
    assert!(actual.parts().coefficient < i128::from(i64::MIN));
    assert!(actual.parts().constant > i128::from(u64::MAX));
    assert_eq!(actual.compare_ratio(1, u32::MAX).unwrap(), Less);
}

#[test]
fn coincident_changes_across_blocks_keep_every_original_index() {
    let path = [point(0, 0), point(8, 0)];
    // 交替布置全程远离目标、两次穿越目标和孤立切触目标，内部共有 3×89 次出现。
    let targets = [
        line([0, 9], [8, 9], 1), line([4, -1], [4, 1], 2), line([4, 1], [4, 2], 1),
    ].repeat(89);
    let result = map(path, &targets).unwrap();
    assert_eq!(result.len(), 5);
    for (k, group) in result.iter().enumerate() {
        assert_eq!(group.parameter().compare_ratio(k as u32, 4).unwrap(), Equal);
        let expected = match k {
            0 | 4 => (0, 0, 267),
            2 => (89, 89, 89),
            _ => (0, 89, 178),
        };
        let counts = group.at();
        assert_eq!((counts.less(), counts.equal(), counts.greater()), expected);
        assert_eq!(group.changes().len(), if k == 0 || k == 4 { 267 } else { 89 });
        for (i, change) in group.changes().enumerate() {
            let row = match k {
                0 => (i, Greater, Some(Greater)),
                1 => (3 * i + 1, Equal, Some(Less)),
                2 => (3 * i + 2, Equal, Some(Greater)),
                3 => (3 * i + 1, Equal, Some(Greater)),
                _ => (i, Greater, None),
            };
            assert_eq!((change.index as usize, change.at, change.after), row);
        }
    }
}
