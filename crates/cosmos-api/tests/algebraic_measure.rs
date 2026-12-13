use cosmos_api::{
    AlgebraicRegion, CancellationToken, ClearanceSupport, MeasureInterval, MeasureUnit,
    Point, RawPoint32, RoundSupport, intersect_region_boundaries, union_round_supports,
};

fn p([x, y]: [i32; 2]) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }
fn disk(x: i32, diameter_nm: u32) -> AlgebraicRegion {
    union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Point(p([x, 0])), diameter_nm,
    }]).unwrap()
}

fn integer(words: &[u32]) -> u128 {
    assert!(words.len() <= 4);
    words.iter().rev().fold(0, |a, &b| a << 32 | u128::from(b))
}

/// 用整数比较实际宽度和独立公式的十进夹逼。单独检查两端，不能只比近似中点。
fn bounds(v: MeasureInterval<'_>, unit: MeasureUnit, floor_billionths: u128) {
    assert_eq!((v.unit, v.requested_width_bits), (unit, 32));
    let (lo, hi) = (integer(v.lower_numerator), integer(v.upper_numerator));
    assert!(v.fraction_bits >= 64 && v.fraction_bits < 128);
    assert!(lo <= hi && hi - lo <= (1u128 << (v.fraction_bits - 32)));
    let step = 1u128 << (v.fraction_bits - 64);
    assert!((lo / step) * 1_000_000_000 >= floor_billionths << 64, "{v:?}");
    assert!(hi.div_ceil(step) * 1_000_000_000 <= (floor_billionths + 1) << 64, "{v:?}");
}

#[test]
fn the_half_nanometre_disk_and_its_closed_boundary_keep_pi() {
    let disk = disk(0, 1);
    let shell = intersect_region_boundaries(&disk, &disk).unwrap();
    let (measure, cost) = disk.measure_with_cost(32, CancellationToken::empty())
        .expect("直接度量代数材料的面积及真边界长");
    let length = shell.curves().measure_length(32).unwrap();
    assert_eq!(cost.edge_count, disk.boundary_piece_count());
    assert_eq!(cost.full_circle_walk_count, 0);
    drop((disk, shell));
    bounds(measure.area().unwrap(), MeasureUnit::SquareNanometre, 785_398_163);
    bounds(measure.boundary_length().unwrap(), MeasureUnit::Nanometre, 3_141_592_653);
    bounds(length.length().unwrap(), MeasureUnit::Nanometre, 3_141_592_653);
}

use cosmos_api::{
    ArcDirection, CancellationState, ContourClosure::Open, DirectedContour, DirectedFragment,
    ErrorCode, ErrorStage, MeasureUnit::{Nanometre, SquareNanometre}, Region, WireSet,
};

fn check(value: &AlgebraicRegion, area: u128, length: u128) {
    let result = value.measure(32).unwrap();
    bounds(result.area().unwrap(), SquareNanometre, area);
    bounds(result.boundary_length().unwrap(), Nanometre, length);
}

#[test]
fn both_compact_coordinate_families_and_a_general_offset_have_the_same_units() {
    let corners = [[0, 0], [10, 0], [0, 10]].map(p);
    let outer = AlgebraicRegion::offset_convex_polygon(&corners, 1).unwrap();
    let inner = AlgebraicRegion::inset_convex_polygon(&corners, 1).unwrap();
    // 原三角形面积 50，周长 L = 20 + 10√2。外扩后分别为 50+L+π 和 L+2π。
    check(&outer, 87_283_728_277, 40_425_320_930);
    // 内缩后直角边长 d = 8−√2，面积 d²/2，周长 (2+√2)d。
    check(&inner, 21_686_291_501, 22_485_281_374);
    let triangle = Region::from_directed_boundaries(&[&[
        DirectedFragment::Segment { start: [0, 0], end: [10, 0] },
        DirectedFragment::Segment { start: [10, 0], end: [0, 10] },
        DirectedFragment::Segment { start: [0, 10], end: [0, 0] },
    ]]).unwrap();
    let general = AlgebraicRegion::offset_region(&triangle, 1).unwrap();
    check(&general, 87_283_728_277, 40_425_320_930);
}

#[test]
fn clockwise_hole_subtracts_area_and_adds_boundary_length() {
    let square = Region::rectangle([-10, -10], [10, 10]).unwrap();
    let hole = disk(0, 4);
    let frame = AlgebraicRegion::difference((&square, &hole)).unwrap();
    check(&frame, 387_433_629_385, 92_566_370_614);
    // 对称差的两条圆周均完整参与，短弧按实际边界方向扣面积。A=8π/3+4√3，L=8π。
    let other = disk(2, 4);
    let xor = AlgebraicRegion::symmetric_difference((&hole, &other)).unwrap();
    check(&xor, 15_305_783_639, 25_132_741_228);
}

#[test]
fn quartic_endpoints_contribute_to_the_chord_the_sweep_and_the_area() {
    let circle = union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Circle { center: p([0, 0]), through: p([2, 2]) }, diameter_nm: 8,
    }]).unwrap();
    let window = Region::rectangle([-9, 1], [9, 9]).unwrap();
    let cap = AlgebraicRegion::intersect((&circle, &window)).unwrap();
    // R=4+2√2，h=√(23+16√2)，α=acos(1/R)。弓形面积 R²α−h，弦与弧长为 2h 和 2Rα。
    check(&cap, 59_634_294_890, 32_954_531_643);
    let line = [DirectedFragment::Segment { start: [-9, 1], end: [9, 1] }];
    let wire = WireSet::from_directed_contours(&[DirectedContour { fragments: &line, closure: Open }]).unwrap();
    let cut = wire.intersect_algebraic_region_ordinary(&circle).unwrap();
    let (length, cost) = cut.curves().measure_length_with_cost(32, CancellationToken::empty()).unwrap();
    assert_eq!(cost.edge_count, 1);
    drop((cut, circle, wire));
    bounds(length.length().unwrap(), Nanometre, 13_509_613_909);
}

#[test]
fn a_ring_collapsed_to_its_center_circle_only_has_curve_length() {
    let ring = |r: i32, direction| {
        let a = [-r, 0];
        let b = [r, 0];
        [(a, b), (b, a)].map(|(start, end)| DirectedFragment::Arc { start, end, center: [0, 0], direction })
    };
    let shell = ring(6, ArcDirection::Counterclockwise);
    let hole = ring(2, ArcDirection::Clockwise);
    let source = Region::from_directed_boundaries(&[&shell, &hole]).unwrap();
    let result = AlgebraicRegion::inset_region_ordinary(&source, 2).unwrap();
    assert!(result.area.is_empty() && result.points.is_empty());
    check(&result.area, 0, 0);
    bounds(result.curves.measure_length(32).unwrap().length().unwrap(), Nanometre, 25_132_741_228);
}

#[test]
fn general_nonquadrant_sweeps_match_the_original_material() {
    use DirectedFragment::{Arc, Segment};
    let [a, b] = [[5, 0], [3, 4]];
    for (start, end, area, length) in [
        (a, b, 1_591_190_225, 9_108_612_045), (b, a, 76_948_626_114, 31_251_586_400),
    ] {
        let r = Region::from_directed_boundaries(&[&[
            Arc { start, end, center: [0, 0], direction: ArcDirection::Counterclockwise },
            Segment { start: end, end: start },
        ]]).unwrap();
        let ordinary = r.measure(32).unwrap();
        let general = AlgebraicRegion::offset_region(&r, 0).unwrap();
        let algebraic = general.measure(32).unwrap();
        for (x, y) in [
            (ordinary.area().unwrap(), algebraic.area().unwrap()),
            (ordinary.boundary_length().unwrap(), algebraic.boundary_length().unwrap()),
        ] {
            assert_eq!(x.fraction_bits, y.fraction_bits);
            assert!(integer(x.lower_numerator) <= integer(y.upper_numerator));
            assert!(integer(y.lower_numerator) <= integer(x.upper_numerator));
        }
        check(&general, area, length);
    }
}

#[test]
fn wide_integer_difference_is_small_even_after_sources_drop() {
    let m = disk(0, 5).measure(384).unwrap();
    for v in [m.area().unwrap(), m.boundary_length().unwrap()] {
        assert_eq!(v.requested_width_bits, 384);
        assert!(v.lower_numerator.len() > 12 && v.fraction_bits >= 384);
        let mut borrow = 0i64;
        let mut gap = Vec::new();
        for i in 0..v.lower_numerator.len().max(v.upper_numerator.len()) {
            let at = |words: &[u32]| i64::from(words.get(i).copied().unwrap_or(0));
            let d = at(v.upper_numerator) - at(v.lower_numerator) - borrow;
            borrow = i64::from(d < 0);
            gap.push(d.rem_euclid(1i64 << 32) as u32);
        }
        assert_eq!(borrow, 0);
        let e = usize::try_from(v.fraction_bits - 384).unwrap();
        let mut bound = vec![0; gap.len().max(e / 32 + 1)];
        gap.resize(bound.len(), 0);
        bound[e / 32] = 1 << (e % 32);
        assert!(gap.iter().rev().cmp(bound.iter().rev()).is_le());
    }
}

#[test]
fn point_only_contact_measures_zero_and_early_cancel_is_not_empty_success() {
    let (a, b) = (disk(0, 4), disk(4, 4));
    let contact = intersect_region_boundaries(&a, &b).unwrap();
    assert_eq!(contact.isolated_points().len(), 1);
    let length = contact.curves().measure_length(8).unwrap();
    let z = length.length().unwrap();
    assert!(z.lower_numerator.is_empty() && z.upper_numerator.is_empty());
    let state = CancellationState::new();
    state.request_cancel();
    for e in [
        a.measure_with_cancel(32, state.token()).err().unwrap(),
        contact.curves().measure_length_with_cancel(32, state.token()).err().unwrap(),
    ] {
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    }
}
