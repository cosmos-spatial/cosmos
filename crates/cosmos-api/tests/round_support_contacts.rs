use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, ClearanceSupport, DirectedFragment, Disk,
    ErrorCode, ErrorStage, Point as P, RawPoint32, RegionIntersectionDimension::{self, Area, Curve, Point},
    RoundSupport, disk_contacts, round_support_clearances, round_support_contacts,
    round_support_contacts_with_cancel,
};

fn line(start: [i32; 2], end: [i32; 2], diameter_nm: u32) -> RoundSupport {
    RoundSupport { support: ClearanceSupport::Fragment(DirectedFragment::Segment { start, end }), diameter_nm }
}

#[test]
fn the_same_zero_clearance_can_mean_a_point_a_curve_or_area() {
    let items = [
        line([-5, 0], [5, 0], 3), line([5, 3], [10, 3], 3),
        line([4, 3], [-4, 3], 3), line([-4, 2], [4, 2], 3),
    ];
    let answer = round_support_contacts(&items);
    assert!(answer.is_ok(), "半纳米半径必须保留截断前的严格关系和等号族");
    let result = answer.unwrap();
    let mut rows: Vec<(u32, RegionIntersectionDimension)> = result.iter()
        .filter(|h| h.indices[0] == 0).map(|h| (h.indices[1], h.dimension)).collect();
    rows.sort_by_key(|r| r.0);
    assert_eq!(rows, [(1, Point), (2, Curve), (3, Area)]);
    assert_eq!(result.get(0), result.iter().next());
    assert_eq!(result.get(result.len()), None);
}

fn p(x: i32, y: i32) -> P { P::try_from_i32(RawPoint32::new(x, y)).unwrap() }
fn disk(x: i32, y: i32, d: u32) -> RoundSupport {
    RoundSupport { support: ClearanceSupport::Point(p(x, y)), diameter_nm: d }
}
fn ring(x: i32, r: i32, d: u32) -> RoundSupport {
    RoundSupport {
        support: ClearanceSupport::Circle { center: p(x, 0), through: p(x + r, 0) }, diameter_nm: d,
    }
}
fn arc(start: [i32; 2], end: [i32; 2], center: [i32; 2], diameter_nm: u32) -> RoundSupport {
    RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Arc { start, end, center, direction: Counterclockwise }),
        diameter_nm,
    }
}

fn check(a: RoundSupport, b: RoundSupport, expected: RegionIntersectionDimension) {
    for input in [[a, b], [b, a]] {
        let hits = round_support_contacts(&input).unwrap();
        let rows: Vec<_> = hits.iter().map(|h| (h.indices, h.dimension)).collect();
        if expected == RegionIntersectionDimension::Empty {
            assert!(rows.is_empty());
        } else {
            assert_eq!(rows, [([0, 1], expected)]);
            assert_eq!(hits.candidate_pairs(), 1);
        }
    }
}

#[test]
fn one_minimizing_endpoint_can_touch_a_whole_opposite_arc() {
    // 第一条弧在左上方，原点是唯一最小位置。第二条弧在右下方，圆心正是原点。
    // 两支撑间最小距离恒由原点和第二弧上任意一点取得。
    let first = arc([0, 0], [-5, 5], [-5, 0], 5);
    let second = arc([0, -5], [5, 0], [0, 0], 5);
    check(first, second, Curve);
    check(line([-4, 0], [0, 0], 5), second, Curve);
    check(disk(0, 0, 5), second, Curve);
    check(first, RoundSupport { diameter_nm: 4, ..second }, RegionIntersectionDimension::Empty);
    check(first, RoundSupport { diameter_nm: 6, ..second }, Area);
}

#[test]
fn concentric_radial_intervals_two_discrete_touches_and_a_traversal_seam() {
    let right = arc([0, -5], [0, 5], [0, 0], 3);
    let left = arc([0, 8], [0, -8], [0, 0], 3);
    // 两个公共径向方向只有正负纵轴。换成上半圆后有整段共同角域。
    check(right, left, Point);
    check(right, arc([8, 0], [-8, 0], [0, 0], 3), Curve);
    check(right, ring(0, 8, 3), Curve);
    check(ring(0, 5, 3), ring(0, 8, 3), Curve);
    check(ring(0, 5, 3), disk(0, 0, 7), Curve);
    // 最近角位于 through，出发和返回是两个时刻，但只贡献一个接触点。
    check(ring(0, 5, 3), ring(11, 3, 3), Point);
    check(ring(0, 5, 3), line([8, -4], [8, 4], 3), Point);
    check(ring(0, 5, 3), line([-2, 0], [2, 0], 3), Point);
    check(ring(0, 5, 3), line([-6, 0], [6, 0], 3), Area);
}

#[test]
fn disk_contacts_agree_on_seven_classes_and_extreme_inputs() {
    let mut items: Vec<_> = (0..38).map(|i| Disk {
        center: p((i * 13) % 29, (i * 7) % 17), diameter_nm: (i % 7) as u32,
    }).collect();
    let m = 1_000_000_000;
    items.extend([
        Disk { center: p(-m, -m), diameter_nm: u32::MAX },
        Disk { center: p(m, m), diameter_nm: u32::MAX },
        Disk { center: p(-m, -m), diameter_nm: 1 },
    ]);
    // 明确放入外切、横交、两个方向的内切与严格包含、重合。
    use cosmos_api::DiskContactKind::*;
    let base = items.len() as u64;
    items.extend([(0, 5), (5, 5), (4, 5), (2, 1), (-2, 9), (0, 1), (0, 9), (0, 5)]
        .map(|(dx, diameter_nm)| Disk { center: p(100 + dx, 100), diameter_nm }));
    let reference = disk_contacts(&items).unwrap();
    for (j, kind) in [
        ExternalTangent, Crossing, FirstContainsSecondTangent, SecondContainsFirstTangent,
        FirstContainsSecond, SecondContainsFirst, Coincident,
    ].into_iter().enumerate() {
        let ids = [base, base + 1 + j as u64];
        let h = reference.iter().find(|h| h.indices == ids).unwrap();
        assert_eq!(h.kind, kind);
        assert_eq!(h.dimension(), if j == 0 { Point } else { Area });
    }
    let mut expected: Vec<_> = reference.iter().map(|h| (h.indices.map(|i| i as u32), h.dimension())).collect();
    let supports: Vec<_> = items.iter().map(|d| RoundSupport {
        support: ClearanceSupport::Point(d.center), diameter_nm: d.diameter_nm,
    }).collect();
    let actual = round_support_contacts(&supports).unwrap();
    let mut found: Vec<_> = actual.iter().map(|h| (h.indices, h.dimension)).collect();
    expected.sort_by_key(|r| r.0);
    found.sort_by_key(|r| r.0);
    assert_eq!(found, expected);
    assert_eq!(actual.candidate_pairs(), reference.cost().closed_box_pairs);
}

#[test]
fn all_and_only_true_zero_gap_pairs_keep_their_original_indices() {
    let trace = line([-10, -10], [10, 10], 2);
    let items = [
        ring(0, 9, 3), trace, disk(3, 1, 0), disk(7, -2, 3), ring(3, 7, 1), trace,
        arc([0, -5], [0, 5], [0, 0], 5), line([2, 1], [1, 20], 2), ring(10, 12, 0),
        disk(-6, -2, 1), line([1, 4], [3, 2], 4), ring(-15, 4, 2), disk(1, 100, 1),
    ];
    let result = round_support_contacts(&items).unwrap();
    let all = round_support_clearances(&items, &items, 0).unwrap();
    let mut expected: Vec<_> = all.iter().filter(|h| h.left_index < h.right_index)
        .map(|h| [h.left_index, h.right_index]).collect();
    let mut got: Vec<_> = result.iter().map(|h| h.indices).collect();
    expected.sort_unstable();
    got.sort_unstable();
    assert_eq!(expected, got);
    assert_eq!(all.candidate_pairs(), result.candidate_pairs() * 2 + 11);
    assert!(result.iter().any(|h| h.indices == [1, 5] && h.dimension == Area));
    assert_eq!(result.cost().borrowed_bytes, core::mem::size_of_val(&items) as u64);
    assert_eq!(result.get(usize::MAX), None);
}

#[test]
fn parallel_and_orthogonal_contacts_preserve_odd_widths_and_large_projections() {
    let m = 1_000_000_000;
    let a = line([-m, -m], [m, -m], 3);
    check(a, line([m, -m + 4], [-m, -m + 4], 5), Curve);
    check(a, line([0, -m + 4], [0, m], 5), Point);
    check(a, disk(m, -m + 4, 4), RegionIntersectionDimension::Empty);
    check(a, disk(m, -m + 4, 6), Area);
    check(line([0, 0], [6, 8], 5), line([-4, 3], [2, 11], 5), Curve);
}

#[test]
fn sparse_singletons_and_invalid_empty_materials() {
    let sparse: Vec<_> = (0..512).map(|i| ring(i * 50, 5, 3)).collect();
    let result = round_support_contacts(&sparse).unwrap();
    assert_eq!((result.candidate_pairs(), result.len()), (0, 0));
    assert!(round_support_contacts(&[]).unwrap().is_empty());
    assert!(round_support_contacts(&[ring(0, 5, 2), disk(0, 0, 0)]).unwrap().is_empty());
    let err = round_support_contacts(&[disk(0, 0, 1), ring(0, 0, 0)]).err().unwrap();
    assert_eq!((err.code, err.input_index), (ErrorCode::ContractMismatch, Some(1)));
    let state = CancellationState::new();
    state.request_cancel();
    let err = round_support_contacts_with_cancel(&[], state.token()).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}
