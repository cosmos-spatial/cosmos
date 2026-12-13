use core::{cmp::Ordering::{self, Equal, Less}, mem::size_of_val};
use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, CircleTraversal, ClearanceFeet, ClearanceSupport,
    DirectedFragment, ErrorCode, ErrorStage, Point, RawPoint32, RoundSegment, RoundSegmentClearanceKind,
    RoundSupport, RoutePiece::{self, Arc, Circle, Line}, arc_nearest_positions, circle_nearest_positions,
    round_segment_clearances, round_support_clearances, round_support_clearances_with_cancel,
    segment_nearest_positions,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }
fn item(support: ClearanceSupport, diameter_nm: u32) -> RoundSupport { RoundSupport { support, diameter_nm } }
fn disk(x: i32, y: i32, d: u32) -> RoundSupport { item(ClearanceSupport::Point(p(x, y)), d) }
fn ring(x: i32, r: i32, d: u32) -> RoundSupport {
    item(ClearanceSupport::Circle { center: p(x, 0), through: p(x + r, 0) }, d)
}
fn line(start: [i32; 2], end: [i32; 2], d: u32) -> RoundSupport {
    item(ClearanceSupport::Fragment(DirectedFragment::Segment { start, end }), d)
}

#[test]
fn keep_every_ordered_pair_across_disconnected_and_repeated_inputs() {
    let trace = line([-2, 0], [2, 0], 3);
    let left = [trace, disk(1, 0, 0), ring(20, 5, 2), trace];
    let right = [disk(0, 4, 3), disk(0, 4, 2), disk(0, 1, 0), ring(20, 7, 2), disk(0, 4, 4)];
    let result = round_support_clearances(&left, &right, 1);
    assert!(result.is_ok(), "不同图元的命中不能按某一侧合并");
    let hits = result.unwrap();
    let mut rows: Vec<_> = hits.iter().map(|h| (h.left_index, h.right_index, h.relation)).collect();
    rows.sort();
    assert_eq!(rows, [(0, 0, Equal), (0, 4, Less), (2, 3, Less), (3, 0, Equal), (3, 4, Less)]);
    assert_eq!(hits.len(), 5);
    assert!(hits.get(5).is_none());
}

fn first(piece: RoutePiece, support: ClearanceSupport) -> ClearanceFeet {
    match piece {
        Line(path) => {
            let nearest = segment_nearest_positions(path, support).unwrap();
            nearest.at(nearest.get(0).unwrap().lower()).unwrap().unwrap()
        }
        Arc(arc) => {
            let nearest = arc_nearest_positions(arc, support).unwrap();
            nearest.at(nearest.get(0).unwrap().lower()).unwrap().unwrap()
        }
        Circle(circle) => {
            let nearest = circle_nearest_positions(circle, support).unwrap();
            nearest.at(nearest.get(0).unwrap().lower()).unwrap().unwrap()
        }
    }
}

fn right_half() -> DirectedFragment {
    DirectedFragment::Arc {
        start: [0, -5], end: [0, 5], center: [0, 0], direction: Counterclockwise,
    }
}

fn actual(a: &[RoundSupport], b: &[RoundSupport], s: u64) -> Vec<(u32, u32, Ordering)> {
    let hits = round_support_clearances(a, b, s).unwrap();
    let mut rows: Vec<_> = hits.iter().map(|h| (h.left_index, h.right_index, h.relation)).collect();
    rows.sort_unstable();
    rows
}

#[test]
fn all_cross_pairs_match_single_piece_minima_in_both_directions() {
    // 独立给出原片范围，逐对读公开最近位置，不经筛选。
    let a = [
        disk(-2, 3, 1), line([-5, 0], [5, 2], 2),
        item(ClearanceSupport::Fragment(right_half()), 3), ring(0, 5, 2),
    ];
    let pieces = [
        Line([p(-2, 3); 2]), Line([p(-5, 0), p(5, 2)]), Arc(right_half()),
        Circle(CircleTraversal { center: p(0, 0), start: p(0, 5), direction: Counterclockwise }),
    ];
    let b = [
        line([6, -2], [7, 6], 1), ring(0, 2, 1), disk(1, 0, 0), a[2],
        disk(-6, 0, 2), ring(9, 3, 2), ring(-30, 2, u32::MAX),
        item(ClearanceSupport::Fragment(DirectedFragment::Arc {
            start: [3, 4], end: [-3, 4], center: [0, 0], direction: Counterclockwise,
        }), 1),
    ];
    for s in [0, 1, 2, u64::MAX] {
        let mut expected = Vec::new();
        for (i, piece) in pieces.into_iter().enumerate() {
            for (j, other) in b.iter().enumerate() {
                let feet = first(piece, other.support);
                let order = feet.compare_round_clearance_nm(a[i].diameter_nm, other.diameter_nm, s).unwrap();
                if let Some(rel @ (Equal | Less)) = order { expected.push((i as u32, j as u32, rel)); }
            }
        }
        assert_eq!(actual(&a, &b, s), expected);
        let mut reverse: Vec<_> = expected.into_iter().map(|(i, j, rel)| (j, i, rel)).collect();
        reverse.sort_unstable();
        assert_eq!(actual(&b, &a, s), reverse);
    }
}

#[test]
fn the_missing_half_and_the_ring_interior_stay_empty() {
    let a = [item(ClearanceSupport::Fragment(right_half()), 3), ring(0, 5, 3)];
    let b = [disk(-5, 0, 1), disk(0, 0, 1), ring(0, 2, 1), ring(12, 3, 3), ring(12, 3, 2)];
    assert_eq!(actual(&a, &b, 0), [(1, 0, Equal)]);
    // 同心圆周中心距 3，扣除 2 后恰为 1。右侧两圆扣除半径后分别为 1 和 1.5。
    assert_eq!(actual(&a, &b, 1), [
        (0, 2, Equal), (0, 3, Equal), (1, 0, Less), (1, 2, Equal), (1, 3, Equal),
    ]);
}

#[test]
fn independent_line_batches_match_round_segments_at_the_physical_bounds() {
    let m = 1_000_000_000;
    let items = [
        line([-m, -m], [m, m], 1), disk(-m, -m, 2), line([-4, 0], [8, 0], 3),
        disk(0, 4, 3), disk(m, m, 1), line([-m, m], [m, 0], u32::MAX), disk(2, 0, 0),
    ];
    let paths = [
        [p(-m, -m), p(m, m)], [p(-m, -m); 2], [p(-4, 0), p(8, 0)], [p(0, 4); 2],
        [p(m, m); 2], [p(-m, m), p(m, 0)], [p(2, 0); 2],
    ];
    let lines = core::array::from_fn::<_, 7, _>(|i| RoundSegment {
        center: paths[i], diameter_nm: items[i].diameter_nm,
    });
    for s in [0, 1, 2_828_427_123, u32::MAX] {
        let original = round_segment_clearances(&lines, &lines, s).unwrap();
        let mut rows: Vec<_> = original.iter().map(|h| {
            let rel = match h.kind { RoundSegmentClearanceKind::Less => Less, RoundSegmentClearanceKind::Equal => Equal };
            (h.indices[0] as u32, h.indices[1] as u32, rel)
        }).collect();
        rows.sort_unstable();
        assert_eq!(actual(&items, &items, u64::from(s)), rows);
    }
    assert_eq!(actual(&items[1..2], &items[4..5], u64::MAX), [(0, 0, Less)]);
}

#[test]
fn overlapping_views_keep_all_roles_and_only_pay_for_the_union() {
    let hits = {
        let items = [disk(5, 0, 1), ring(0, 5, 1), disk(5, 0, 1)];
        let bytes = size_of_val(&items) as u64;
        let partial = round_support_clearances(&items[..2], &items[1..], 0).unwrap();
        assert_eq!(partial.cost().borrowed_bytes, bytes);
        assert_eq!(partial.len(), 4);
        assert_eq!(actual(&items[..2], &items[1..], 0), [
            (0, 0, Equal), (0, 1, Equal), (1, 0, Equal), (1, 1, Equal),
        ]);
        let full = round_support_clearances(&items, &items, 0).unwrap();
        assert_eq!(full.cost().borrowed_bytes, bytes);
        full
    };
    assert_eq!((hits.candidate_pairs(), hits.len()), (9, 9));
    assert_eq!(hits.iter().filter(|h| h.left_index == h.right_index).count(), 3);
    assert_eq!(hits.get(0), hits.iter().next());
    assert_eq!(hits.get(usize::MAX), None);
}

#[test]
fn sparse_odd_widths_prune_a_half_nanometer_gap_before_exact_distance() {
    let items: Vec<_> = (0..512).map(|i| {
        if i % 2 == 0 { ring(i * 100, 5, 3) } else { disk(i * 100 + 5, 0, 3) }
    }).collect();
    let pads: Vec<_> = (0..512).map(|i| disk(i * 100 + 9, 0, if i % 3 == 0 { 2 } else { 3 })).collect();
    let hits = round_support_clearances(&items, &pads, 1).unwrap();
    assert_eq!((hits.candidate_pairs(), hits.len()), (341, 341));
    assert!(hits.iter().all(|h| h.left_index == h.right_index && h.left_index % 3 != 0 && h.relation == Equal));
}

#[test]
fn empty_material_still_checks_both_input_domains_and_cancellation() {
    let left = [disk(0, 0, 0), ring(0, 5, 0)];
    let right = [disk(0, 0, 2), ring(0, 0, 0)];
    assert!(round_support_clearances(&left, &right[..1], u64::MAX).unwrap().is_empty());
    assert!(round_support_clearances(&right[..1], &[], 0).unwrap().is_empty());
    for (a, b, index) in [(&left[..], &right[..], 3), (&[], &right[..], 1), (&right[..], &right[..], 1)] {
        let err = round_support_clearances(a, b, 0).err().unwrap();
        assert_eq!((err.code, err.input_index), (ErrorCode::ContractMismatch, Some(index)));
    }
    let state = CancellationState::new();
    state.request_cancel();
    let err = round_support_clearances_with_cancel(&[], &[], 0, state.token()).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}
