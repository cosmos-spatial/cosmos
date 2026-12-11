extern crate std;

use super::{
    WORKING_SET_LIMIT, borrowed_bytes, check_complete_event_embedding, cost, curves, ordinary_intersection_published_supports,
    with_bound_open_fragments, with_complete_contour_events,
};
use crate::{
    DirectedContour, DirectedFragment, PublishedSupport, PublishedSupportContacts, SupportCarrier, SupportPoint, SupportRational,
    intersect_published_supports, isolated_contacts_published_supports, publish_integer_support,
    publish::prepare_disjoint_common_curves,
    support_intersection::regular::{prepare_selected, verify_intersection_coverage},
};
use cosmos_foundation::CancellationToken;
use cosmos_intersection::{ArcDirection::Counterclockwise, ContourClosure::Open};
use cosmos_numeric::IntegerSign;
use cosmos_runtime::ResourceLedger;
use std::{hint::black_box, time::Instant, vec::Vec};

const TOKEN: CancellationToken<'_> = CancellationToken::empty();
const COUNT: usize = 256;

#[test]
#[ignore = "Release 普通交成本样本"]
fn release_mixed_support_intersection_and_projection_cost() {
    let segment = |start, end| DirectedFragment::Segment { start, end };
    let mut left: Vec<_> = (0..COUNT as i32).map(|i| segment([0, 3*i], [16, 3*i])).collect();
    let mut right: Vec<_> = (0..COUNT as i32).map(|i| segment([8, 3*i], [24, 3*i])).collect();
    left.push(segment([0, 1000], [16, 1000]));
    right.push(segment([2, 999], [2, 1001]));
    let a = publish(&left);
    let b = publish(&right);
    let [joint, staged] = compare(&a, &b, verify);
    let local = phases(&a, &b, COUNT);
    let [direct, projection, coverage, normalization] = local;
    std::println!("256 条共线重合和 1 个孤立交点。联合 {joint} μs，分项 {staged} μs。已检排列后直接签发共段 {direct} μs。通用路径投影 {projection} μs、覆盖核验 {coverage} μs、局部规范化及冻结 {normalization} μs。");
}

#[test]
#[ignore = "Release 同圆重叠和相切成本样本"]
fn release_analytic_support_intersection_cost() {
    const CELLS: usize = 24;
    let mut left = Vec::new();
    let mut right = Vec::new();
    for i in 0..CELLS as i32 {
        let x = 20 * i;
        let arc = |start, end| DirectedFragment::Arc { start, end, center: [x, 0], direction: Counterclockwise };
        left.push(arc([x + 5, 0], [x, -5]));
        right.push(arc([x - 5, 0], [x, 5]));
        // (-3,4) 是 A 的左上弧内部且不在 B 的弧上，方向 (4,3) 与半径严格垂直。
        right.push(DirectedFragment::Segment { start: [x - 7, 1], end: [x + 1, 7] });
    }
    let a = publish(&left);
    let b = publish(&right);
    let [joint, staged] = compare(&a, &b, |curves, points| {
        assert_eq!((curves.edge_count(), points.point_count()), (2 * CELLS, CELLS));
        let mut seen = [[false; 2]; CELLS];
        for index in 0..curves.edge_count() {
            let edge = curves.edge(index).unwrap();
            let SupportCarrier::Circle { h, k, radius_squared } = edge.carrier else { panic!("圆弧须保持解析载体"); };
            let x = integer(h);
            assert_eq!((x % 20, integer(k), integer(radius_squared)), (0, 0, 25));
            let [start, end] = edge.endpoints.map(|point| coordinate(curves.point(point).unwrap()));
            let side = if start == [x + 5, 0] {
                assert_eq!(end, [x, 5]);
                0
            } else {
                assert_eq!((start, end), ([x - 5, 0], [x, -5]));
                1
            };
            let used = &mut seen[(x / 20) as usize][side];
            assert!(!*used);
            *used = true;
        }
        for i in 0..CELLS {
            assert_eq!(coordinate(points.point(i).unwrap()), [20 * i as i32 - 3, 4]);
        }
        assert!(seen.into_iter().flatten().all(|used| used));
    });
    let [direct, projection, coverage, normalization] = phases(&a, &b, CELLS * 2);
    std::println!("24 组半径 5 同圆部分重合与直线相切。48 条解析共弧和 24 个孤点，联合 {joint} μs，等价分项 {staged} μs。已检排列后，直接签发共弧 {direct} μs。通用路径投影 {projection} μs、覆盖核验 {coverage} μs、局部规范化及冻结 {normalization} μs。");
}

fn phases(a: &PublishedSupport, b: &PublishedSupport, expected: usize) -> [u128; 4] {
    let fixed = cost::control_bytes().unwrap();
    let ledger = || ResourceLedger::new(borrowed_bytes(a, b).unwrap(), fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let local_ledger = ledger();
    let local = with_bound_open_fragments([a, b], &local_ledger, TOKEN, |source| {
        let original = source.contours();
        with_complete_contour_events(original, original.len(), source.bits(), &local_ledger, TOKEN, |complete| {
            source.verify([a, b], complete.events().original_contours(), TOKEN)?;
            let checked = check_complete_event_embedding(complete, original, &local_ledger, TOKEN)?;
            let (left, right) = source.fragments().split_at(a.edge_count());
            let [mut direct, mut projection, mut coverage, mut normalization] = [[0; 7]; 4];
            for i in 0..7 {
                let start = Instant::now();
                let frozen = black_box(prepare_disjoint_common_curves(&checked, left.len(), source.bits()[0], &local_ledger, TOKEN)?).unwrap();
                direct[i] = start.elapsed().as_micros();
                let (_, shape) = frozen.into_parts();
                assert_eq!(shape.edges, expected);
                let start = Instant::now();
                let prepared = curves::with_common_curves(&checked, left.len(), &local_ledger, TOKEN, |candidate, [h, e]| {
                    projection[i] = start.elapsed().as_micros();
                    let [h0, e0] = source.bits();
                    let bits = [h.max(h0), e.max(e0)];
                    let start = Instant::now();
                    verify_intersection_coverage([left, right, candidate], bits, &local_ledger, TOKEN)?;
                    coverage[i] = start.elapsed().as_micros();
                    let start = Instant::now();
                    let frozen = black_box(prepare_selected(candidate, bits, &local_ledger, TOKEN, |_| Ok(()))?);
                    normalization[i] = start.elapsed().as_micros();
                    Ok(frozen)
                })?;
                let (_, shape) = prepared.into_parts();
                assert_eq!(shape.edges, expected);
            }
            Ok([direct, projection, coverage, normalization].map(median))
        })
    }).unwrap();
    local_ledger.seal().unwrap();
    local
}

fn publish(segments: &[DirectedFragment]) -> PublishedSupport {
    let contours: Vec<_> = segments.iter().map(|piece| DirectedContour { fragments: core::slice::from_ref(piece), closure: Open }).collect();
    publish_integer_support(&contours, TOKEN, 0).unwrap()
}

fn compare(a: &PublishedSupport, b: &PublishedSupport, verify: impl Fn(&PublishedSupport, &PublishedSupportContacts)) -> [u128; 2] {
    let mut joint = [0; 7];
    let mut staged = [0; 7];
    for (joint, staged) in joint.iter_mut().zip(&mut staged) {
        let start = Instant::now();
        let (curves, points) = black_box(ordinary_intersection_published_supports(a, b, TOKEN, 0).unwrap());
        *joint = start.elapsed().as_micros();
        verify(&curves, &points);
        drop((curves, points));

        let start = Instant::now();
        let curves = black_box(intersect_published_supports(a, b, TOKEN).unwrap());
        let points = black_box(isolated_contacts_published_supports(a, b, TOKEN).unwrap());
        *staged = start.elapsed().as_micros();
        verify(&curves, &points);
    }
    [median(joint), median(staged)]
}

fn median(mut costs: [u128; 7]) -> u128 {
    costs.sort_unstable();
    costs[3]
}

fn verify(curves: &PublishedSupport, points: &PublishedSupportContacts) {
    assert_eq!((curves.edge_count(), points.point_count()), (COUNT, 1));
    assert_eq!(coordinate(points.point(0).unwrap()), [2, 1000]);
    let mut expected = [false; COUNT];
    for id in 0..COUNT {
        let edge = curves.edge(id).unwrap();
        let [a, b] = edge.endpoints.map(|point| coordinate(curves.point(point).unwrap()));
        assert_eq!((a[0], b[0], a[1], a[1] % 3), (8, 16, b[1], 0));
        let row = &mut expected[(a[1] / 3) as usize];
        assert!(!*row);
        *row = true;
    }
    assert!(expected.into_iter().all(|seen| seen));
}

fn coordinate(point: SupportPoint<'_>) -> [i32; 2] {
    point.0.map(|axis| {
        assert!(axis.radical().is_none());
        integer(axis.center())
    })
}

fn integer(value: SupportRational<'_>) -> i32 {
    assert_eq!(value.denominator_limbs(), [1]);
    match (value.sign(), value.numerator_limbs()) {
        (IntegerSign::Zero, []) => 0,
        (IntegerSign::Positive, [n]) => i32::try_from(*n).unwrap(),
        (IntegerSign::Negative, [n]) => -i32::try_from(*n).unwrap(),
        _ => panic!("结果应为小整数"),
    }
}
