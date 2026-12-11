#![forbid(unsafe_code)]

use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, CancellationToken, ContourClosure::Open,
    DirectedContour, DirectedFragment::{self, Arc, Segment}, Disk, ErrorCode, ErrorStage, IntegerSign,
    MeasureInterval, MeasureUnit, Point, RawPoint32, Region, RegionSimilarity, SimilarityOrientation::Preserving,
    SimilarityRational, WireSet, difference, intersect, symmetric_difference, union_disks,
};

fn disk(center: [i32; 2], radius: u32) -> Region {
    let [x, y] = center;
    let center = Point::try_from_i32(RawPoint32::new(x, y)).unwrap();
    union_disks(&[Disk { center, diameter_nm: 2 * radius }]).unwrap()
}

fn wire(fragments: &[DirectedFragment]) -> WireSet {
    WireSet::from_directed_contours(&[DirectedContour { closure: Open, fragments }]).unwrap()
}

fn numerator(words: &[u32]) -> u128 {
    assert!(words.len() <= 4);
    words.iter().rev().fold(0, |a, &b| (a << 32) | u128::from(b))
}

/// 独立十进有理参考夹逼。测试输出整体落在参考内，并用实际整数差独立核对精度。
fn reference(value: MeasureInterval<'_>, unit: MeasureUnit, requested: u32, at_1e9: u128) {
    assert_eq!((value.unit, value.requested_width_bits), (unit, requested));
    let lo = numerator(value.lower_numerator);
    let hi = numerator(value.upper_numerator);
    let shift = value.fraction_bits - 64;
    let rounded_lo = lo >> shift;
    let rounded_hi = hi.div_ceil(1 << shift);
    assert!(rounded_lo * 1_000_000_000 >= at_1e9 << 64, "{value:?}");
    assert!(rounded_hi * 1_000_000_000 <= (at_1e9 + 1) << 64, "{value:?}");
    assert!(lo <= hi && hi - lo <= 1 << (value.fraction_bits - u64::from(requested)));
}

fn region_reference(region: &Region, expected: [u128; 2]) {
    let out = region.measure(32).unwrap();
    reference(out.area().unwrap(), MeasureUnit::SquareNanometre, 32, expected[0]);
    reference(out.boundary_length().unwrap(), MeasureUnit::Nanometre, 32, expected[1]);
}

#[test]
fn area_preserves_actual_circle_hole_and_mixed_xor_direction() {
    let a = disk([0, 0], 2);
    let b = disk([2, 0], 2);
    let xor = symmetric_difference(&a, &b).unwrap();
    assert_eq!(xor.walk_count(), 2);
    // A=8π/3+4√3，L=8π。每个圆都留在边界，但不能忽略这个圆上的真实弧向。
    let (out, cost) = xor.measure_with_cost(32, CancellationToken::empty()).unwrap();
    assert_eq!(cost.full_circle_walk_count, 0);
    let edge_count = xor.edge_count();
    drop(xor);
    assert_eq!(cost.edge_count, edge_count);
    assert!(cost.peak_controlled_bytes >= cost.borrowed_bytes + cost.result_allocation_bytes);
    reference(out.area().unwrap(), MeasureUnit::SquareNanometre, 32, 15_305_783_639);
    reference(out.boundary_length().unwrap(), MeasureUnit::Nanometre, 32, 25_132_741_228);

    let frame = Region::rectangle([-5, -5], [5, 5]).unwrap();
    let holed = difference(&frame, &a).unwrap();
    let (out, cost) = holed.measure_with_cost(32, CancellationToken::empty()).unwrap();
    assert_eq!(cost.full_circle_walk_count, 1);
    reference(out.area().unwrap(), MeasureUnit::SquareNanometre, 32, 87_433_629_385);
    reference(out.boundary_length().unwrap(), MeasureUnit::Nanometre, 32, 52_566_370_614);
}

#[test]
fn arbitrary_short_and_long_sweep_survive_translation() {
    let [s, t] = [[5, 0], [3, 4]];
    let arc = |start, end| Arc { start, end, center: [0, 0], direction: Counterclockwise };
    let cap = |s, t| Region::from_directed_boundaries(&[&[arc(s, t), Segment { start: t, end: s }]]).unwrap();
    let short = cap(s, t);
    // 短扫角 2 atan(1/2)，长扫角 2π−2 atan(1/2)，两者弦长均为 √20。
    region_reference(&short, [1_591_190_225, 9_108_612_045]);
    region_reference(&cap(t, s), [76_948_626_114, 31_251_586_400]);
    let shifted = short.transform(RegionSimilarity::from_integers([1, 0], [1_700_000_000, -1_900_000_000], Preserving)).unwrap();
    region_reference(&shifted, [1_591_190_225, 9_108_612_045]);
}

#[test]
fn clipped_circle_arc_has_endpoints_from_distinct_quadratic_fields() {
    let clip = Region::rectangle([1, 2], [10, 10]).unwrap();
    let cap = intersect(&disk([0, 0], 5), &clip).unwrap();
    assert_eq!(cap.edge_count(), 3);
    let arc = (0..cap.edge_count()).map(|i| cap.edge(i).unwrap())
        .find(|edge| matches!(edge.geometry, cosmos_api::RegionGeometry::Arc { .. })).unwrap();
    let [a, b] = arc.endpoints.map(|id| cap.point(id).unwrap().0);
    let [root_a, root_b] = [a[0].radical().unwrap().1, b[1].radical().unwrap().1];
    assert_eq!(root_a.numerator_limbs(), &[21]);
    assert_eq!(root_b.numerator_limbs(), &[24]);
    // θ = acos(1/5)−asin(2/5)。两条直边交于 (1,2)，独立积分中只剩弧的平移项。
    region_reference(&cap, [6_941_954_061, 11_271_162_980]);
}

#[test]
fn repeated_wire_uses_support_and_empty_result_is_exact_zero() {
    let source = wire(&[
        Segment { start: [0, 0], end: [5, 0] }, Segment { start: [5, 0], end: [2, 0] },
    ]);
    let out = source.measure_length(24).unwrap();
    let length = out.length().unwrap();
    assert_eq!((length.unit, length.requested_width_bits), (MeasureUnit::Nanometre, 24));
    assert_eq!(length.lower_numerator, length.upper_numerator);
    assert_eq!(numerator(length.lower_numerator), 5 << length.fraction_bits);

    let empty = Region::from_directed_boundaries(&[]).unwrap().measure(512).unwrap();
    for zero in [empty.area().unwrap(), empty.boundary_length().unwrap()] {
        assert!(zero.lower_numerator.is_empty() && zero.upper_numerator.is_empty());
    }
    let empty = WireSet::from_directed_contours(&[]).unwrap().measure_length(512).unwrap();
    assert!(empty.length().unwrap().upper_numerator.is_empty());
}

#[test]
fn wide_bounds_refine_and_early_cancel_preserves_original() {
    let scale = SimilarityRational { sign: IntegerSign::Positive, numerator: &[0, 0, 0, 0, 1], denominator: &[1] };
    let zero = SimilarityRational { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] };
    let source = disk([0, 0], 1).transform(RegionSimilarity::from_limbs([scale, zero], [zero; 2], Preserving)).unwrap();
    let canceled = CancellationState::new();
    canceled.request_cancel();
    let error = source.measure_with_cancel(32, canceled.token()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    let (out, cost) = source.measure_with_cost(32, CancellationToken::empty()).unwrap();
    assert!(cost.refinement_rounds > 1);
    drop(source);
    let area = out.area().unwrap();
    assert!(area.lower_numerator.len() > 12);
    assert_ne!(area.lower_numerator, area.upper_numerator);
    // 面积为 π·2^256，其整数部分最高字的有效位长度为 258。
    let bit_len = |limbs: &[u32]| (limbs.len() - 1) as u64 * 32 + u64::from(32 - limbs.last().unwrap().leading_zeros());
    assert_eq!(bit_len(area.lower_numerator), area.fraction_bits + 258);

    let wire_source = wire(&[Segment { start: [0, 0], end: [1, 1] }]);
    let length = wire_source.measure_length(384).unwrap();
    drop(wire_source);
    let diag = length.length().unwrap();
    assert_eq!((diag.unit, diag.requested_width_bits, diag.fraction_bits), (MeasureUnit::Nanometre, 384, 448));
    let [lower, upper] = [diag.lower_numerator, diag.upper_numerator];
    assert_eq!((lower.len(), upper.len()), (15, 15));
    // Python 整数 isqrt(1 << (2*448+1)) 的完整小端字。平方严格夹住根内数，
    // 故上界为下界加一个工作格。两端均超出数值内联容量。
    let expected_lower = [0x8738f694u32, 0x1ee950bc, 0xb907b672, 0x5163fcdf, 0x75714587,
        0x95f90608, 0x0667322a, 0xda2f590b, 0x12775099, 0x3adec175,
        0xea957d3e, 0xb2fb1366, 0xf3bcc908, 0x6a09e667, 1];
    let mut expected_upper = expected_lower;
    expected_upper[0] += 1;
    assert_eq!(lower, expected_lower);
    assert_eq!(upper, expected_upper);
    assert_eq!(upper[1..], lower[1..]);
    let width_steps = upper[0].checked_sub(lower[0]).unwrap();
    assert_eq!(width_steps, 1);
    assert!(u128::from(width_steps) <= (1u128 << (diag.fraction_bits - u64::from(diag.requested_width_bits))));
}
