use cosmos_api::{
    CancellationState, ErrorCode, ErrorStage, Point, RawPoint32, RoundSegment,
    RoundSegmentClearanceKind::{Equal, Less},
    round_segment_clearances, round_segment_clearances_with_cancel,
};
use std::mem::size_of;

fn point((x, y): (i32, i32)) -> Point {
    Point::try_from_i32(RawPoint32::new(x, y)).unwrap()
}

fn segment(a: (i32, i32), b: (i32, i32), diameter_nm: u32) -> RoundSegment {
    RoundSegment { center: [point(a), point(b)], diameter_nm }
}

fn disk(x: i32, y: i32, d: u32) -> RoundSegment { segment((x, y), (x, y), d) }

#[test]
fn overlapping_views_keep_distinct_left_right_occurrences_and_self_pairs() {
    let a = disk(0, 0, 3);
    let b = disk(3, 0, 3);
    let source = [a, b, disk(0, 0, 0), a];
    let overlap = round_segment_clearances(&source[..3], &source[1..], 0).unwrap();
    assert_eq!(overlap.cost().borrowed_bytes, (4 * size_of::<RoundSegment>()) as u64);
    let mut actual: Vec<_> = overlap.iter().map(|r| { assert_eq!(r.kind, Equal); r.indices }).collect();
    actual.sort_unstable();
    assert_eq!(actual, [[0, 0], [0, 2], [1, 0], [1, 2]]);
    let identical = round_segment_clearances(&source, &source, 1).unwrap();
    assert_eq!(identical.cost().borrowed_bytes, std::mem::size_of_val(&source) as u64);
    assert_eq!(identical.len(), 9);
    assert_eq!(identical.iter().filter(|r| r.indices[0] == r.indices[1]).count(), 3);
    assert_eq!(identical.get(identical.len()), None);
    assert_eq!(identical.get(0), identical.iter().next());
    let empty = round_segment_clearances(&[], &source, 0).unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.cost().borrowed_bytes, identical.cost().borrowed_bytes);

    let mut indexed = [disk(0, 0, 0); 34];
    indexed[..4].copy_from_slice(&source);
    let indexed_overlap = round_segment_clearances(&indexed[..33], &indexed[1..], 0).unwrap();
    let mut actual: Vec<_> = indexed_overlap.iter().map(|row| row.indices).collect();
    actual.sort_unstable();
    assert_eq!(indexed_overlap.cost().borrowed_bytes, std::mem::size_of_val(&indexed) as u64);
    assert_eq!(actual, [[0, 0], [0, 2], [1, 0], [1, 2], [3, 0], [3, 2]]);
}

#[test]
fn full_p0_and_u32_bounds_survive_index_order_and_outputs_own_their_rows() {
    let result = {
        let mut left = [disk(0, 0, 0); 33];
        let mut right = left;
        left[3] = segment((-1_000_000_000, -1_000_000_000), (1_000_000_000, 1_000_000_000), u32::MAX);
        left[16] = disk(-1_000_000_000, -1_000_000_000, 1);
        right[4] = disk(1_000_000_000, 1_000_000_000, u32::MAX);
        right[7] = segment((1_000_000_000, -1_000_000_000), (-1_000_000_000, 0), 5);
        round_segment_clearances(&left, &right, u32::MAX).unwrap()
    };
    assert_eq!(result.cost().closed_box_pairs, 4);
    assert_eq!(result.len(), 4);
    assert!(result.iter().all(|r| r.kind == Less));
}

#[test]
fn a_live_cancellation_state_is_charged_once_in_addition_to_the_token() {
    let cancel = CancellationState::new();
    let baseline = round_segment_clearances(&[], &[], 0).unwrap().cost();
    let active = round_segment_clearances_with_cancel(&[], &[], 0, cancel.token()).unwrap().cost();
    let bytes = cancel.token().borrowed_state_bytes() as u64;
    assert_eq!(bytes, size_of::<CancellationState>() as u64);
    assert!(bytes > 0);
    assert_eq!(active.peak_controlled_bytes, baseline.peak_controlled_bytes + bytes);
    assert_eq!(active.borrowed_bytes, 0);
    assert_eq!(active.result_allocation_bytes, baseline.result_allocation_bytes);
    assert_eq!(active.closed_box_pairs, 0);
}

#[test]
fn cancelled_public_query_preserves_input_validation_stage() {
    let cancel = CancellationState::new();
    cancel.request_cancel();
    let error = round_segment_clearances_with_cancel(&[], &[], 0, cancel.token()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}

#[test]
fn unique_axis_contact_can_be_the_only_hit_or_a_box_false_positive() {
    let left = [disk(0, 0, 3)];
    // 两种 Y 位置都保持相同的 X 闭端接触。只有 Y 也对齐时两盘才真正相切。
    let tangent = round_segment_clearances(&left, &[disk(3, 0, 3)], 0).unwrap();
    assert_eq!(tangent.cost().closed_box_pairs, 1);
    assert_eq!(tangent.len(), 1);
    let hit = tangent.get(0).unwrap();
    assert_eq!((hit.indices, hit.kind), ([0, 0], Equal));

    let separate = round_segment_clearances(&left, &[disk(3, 1, 3)], 0).unwrap();
    assert_eq!(separate.cost().closed_box_pairs, 1);
    assert!(separate.is_empty());
}
