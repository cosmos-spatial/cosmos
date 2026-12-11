use cosmos_api::{AlgebraicRationalView, AlgebraicScalarPart::{self, Constant, Denominator, Radicand, Weight},
    AlgebraicScalarView, ArcDirection::{Clockwise, Counterclockwise}, CancellationState, ContourClosure,
    DirectedContour, DirectedFragment, Disk, DistanceGeometry::{Point as P, Region as R, Wire as W},
    ErrorCode, NearestPoints, Point, RawPoint32, Region, WireSet, difference, nearest_points,
    nearest_points_with_cancel, union_disks};
use core::cmp::Ordering::{Equal, Greater, Less};

#[path = "nearest_points/chains.rs"]
mod chains;

fn point(x: i32, y: i32) -> Point {
    Point::try_from_i32(RawPoint32::new(x, y)).unwrap()
}

fn wire(fragment: DirectedFragment) -> WireSet {
    WireSet::from_directed_contours(&[DirectedContour { fragments: &[fragment], closure: ContourClosure::Open }]).unwrap()
}

fn segment(start: [i32; 2], end: [i32; 2]) -> WireSet { wire(DirectedFragment::Segment { start, end }) }

fn ratio(value: AlgebraicRationalView<'_>) -> (i128, i128) {
    let word = |limbs: &[u32]| limbs.iter().rev().fold(0i128, |n, &part| (n << 32) + i128::from(part));
    (word(value.numerator_limbs()) * i128::from(value.sign()), word(value.denominator_limbs()))
}

fn coefficient(value: AlgebraicScalarView<'_>, part: AlgebraicScalarPart, mask: usize, expected: (i128, i128)) {
    assert_eq!(ratio(value.coefficient(part, mask).unwrap()), expected);
}

fn scalar_ratio(value: AlgebraicScalarView<'_>) -> (i128, i128) {
    fn add((a, b): (i128, i128), (c, d): (i128, i128)) -> (i128, i128) { (a * d + c * b, b * d) }
    fn mul((a, b): (i128, i128), (c, d): (i128, i128)) -> (i128, i128) { (a * c, b * d) }
    fn sqrt((a, b): (i128, i128)) -> (i128, i128) {
        let [x, y] = [a, b].map(|n| u128::try_from(n).unwrap().isqrt() as i128);
        assert_eq!([x * x, y * y], [a, b]);
        (x, y)
    }
    let part = |kind| {
        let mut value_sum = (0, 1);
        for mask in 0..(1 << value.source_root_count()) {
            let mut term = ratio(value.coefficient(kind, mask).unwrap());
            if term.0 == 0 { continue; }
            for axis in 0..value.source_root_count() {
                if mask & (1 << axis) != 0 { term = mul(term, sqrt(ratio(value.source_radicand(axis).unwrap()))); }
            }
            value_sum = add(value_sum, term);
        }
        value_sum
    };
    let constant = part(Constant);
    let weight = part(Weight);
    let numerator = if weight.0 == 0 { constant } else { add(constant, mul(weight, sqrt(part(Radicand)))) };
    let (a, b) = part(Denominator);
    mul(numerator, (b, a))
}

fn expect_ratio(value: AlgebraicScalarView<'_>, a: i128, b: i128) {
    let (x, y) = scalar_ratio(value);
    assert_eq!(x * b, y * a);
}

fn expect_point(value: [AlgebraicScalarView<'_>; 2], expected: [i128; 2]) {
    for (actual, target) in value.into_iter().zip(expected) { expect_ratio(actual, target, 1); }
}

fn expect_pair(result: &NearestPoints, squared: i128, left: [i128; 2], right: [i128; 2]) {
    expect_ratio(result.squared_distance(), squared, 1);
    expect_point(result.left(), left);
    expect_point(result.right(), right);
}

#[test]
fn point_pair_squared_distance_and_order() {
    let result = nearest_points(P(point(2, -4)), P(point(-1, 0))).unwrap().unwrap();
    expect_pair(&result, 25, [2, -4], [-1, 0]);
    let length = result.distance_nm();
    assert_eq!(length.compare_integer_nm(4).unwrap(), Greater);
    assert_eq!(length.compare_integer_nm(5).unwrap(), Equal);
    assert_eq!(length.compare_integer_nm(6).unwrap(), Less);
    assert_eq!(length.compare_integer_nm(u64::MAX).unwrap(), Less);
    let a = -1_000_000_000;
    let b = 1_000_000_000;
    let result = nearest_points(P(point(a, b)), P(point(b, a))).unwrap().unwrap();
    expect_pair(&result, 8_000_000_000_000_000_000, [a.into(), b.into()], [b.into(), a.into()]);
}

#[test]
fn point_segment_projection_caps_and_lifetime() {
    let result = {
        let edge = segment([0, 0], [4, 4]);
        let q = P(point(2, 1));
        let direct = nearest_points(q, W(&edge)).unwrap().unwrap();
        expect_ratio(direct.squared_distance(), 1, 2);
        assert_eq!(direct.distance_nm().compare_integer_nm(0).unwrap(), Greater);
        assert_eq!(direct.distance_nm().compare_integer_nm(1).unwrap(), Less);
        expect_point(direct.left(), [2, 1]);
        for x in direct.right() { expect_ratio(x, 3, 2); }
        expect_pair(&nearest_points(P(point(10, 1)), W(&edge)).unwrap().unwrap(), 45, [10, 1], [4, 4]);
        nearest_points(W(&edge), q).unwrap().unwrap()
    };
    expect_ratio(result.squared_distance(), 1, 2);
    for x in result.left() { expect_ratio(x, 3, 2); }
    expect_point(result.right(), [2, 1]);
}

#[test]
fn point_arc_forward_foot_reverse_cap_and_center() {
    let arc = |direction| wire(DirectedFragment::Arc { start: [2, 0], end: [0, 2], center: [0, 0], direction });
    let quarter = arc(Counterclockwise);
    let long = arc(Clockwise);
    let result = nearest_points(P(point(2, 2)), W(&quarter)).unwrap().unwrap();
    let squared = result.squared_distance();
    // 12−2√32，足点两轴均为 2√32/8。
    coefficient(squared, Constant, 0, (12, 1));
    coefficient(squared, Weight, 0, (-2, 1));
    coefficient(squared, Radicand, 0, (32, 1));
    for axis in result.right() {
        coefficient(axis, Constant, 0, (0, 1));
        coefficient(axis, Weight, 0, (2, 1));
        coefficient(axis, Radicand, 0, (32, 1));
        coefficient(axis, Denominator, 0, (8, 1));
    }
    let result = nearest_points(P(point(2, 2)), W(&long)).unwrap().unwrap();
    expect_ratio(result.squared_distance(), 4, 1);
    let target = result.right().map(scalar_ratio).map(|(a, b)| a / b);
    assert!([[2, 0], [0, 2]].contains(&target));
    let center = nearest_points(P(point(0, 0)), W(&quarter)).unwrap().unwrap();
    expect_ratio(center.squared_distance(), 4, 1);
    let target = center.right().map(scalar_ratio).map(|(a, b)| a / b);
    assert!([[2, 0], [0, 2]].contains(&target));
}

#[test]
fn straight_and_circular_common_normals() {
    let line = segment([-3, 3], [3, 3]);
    let top = wire(DirectedFragment::Arc { start: [2, 0], end: [-2, 0], center: [0, 0], direction: Counterclockwise });
    expect_pair(&nearest_points(W(&line), W(&top)).unwrap().unwrap(), 1, [0, 3], [0, 2]);
    expect_pair(&nearest_points(W(&top), W(&line)).unwrap().unwrap(), 1, [0, 2], [0, 3]);

    let right = wire(DirectedFragment::Arc { start: [0, -2], end: [0, 2], center: [0, 0], direction: Counterclockwise });
    let left = wire(DirectedFragment::Arc { start: [6, 2], end: [6, -2], center: [6, 0], direction: Counterclockwise });
    expect_pair(&nearest_points(W(&right), W(&left)).unwrap().unwrap(), 4, [2, 0], [4, 0]);

    let parallel = segment([-2, 7], [2, 7]);
    let result = nearest_points(W(&line), W(&parallel)).unwrap().unwrap();
    expect_ratio(result.squared_distance(), 16, 1);
    assert_eq!(scalar_ratio(result.left()[0]), scalar_ratio(result.right()[0]));
    expect_ratio(result.left()[1], 3, 1);
    expect_ratio(result.right()[1], 7, 1);

    let concentric = wire(DirectedFragment::Arc { start: [0, 4], end: [-4, 0], center: [0, 0], direction: Counterclockwise });
    expect_ratio(nearest_points(W(&top), W(&concentric)).unwrap().unwrap().squared_distance(), 4, 1);
}

#[test]
fn two_independent_roots_in_common_normal() {
    let a = wire(DirectedFragment::Arc { start: [1, -1], end: [1, 1], center: [0, 0], direction: Counterclockwise });
    let b = wire(DirectedFragment::Arc { start: [6, 4], end: [6, 0], center: [7, 2], direction: Counterclockwise });
    let result = nearest_points(W(&a), W(&b)).unwrap().unwrap();
    let value = result.squared_distance();
    // u=√(2/53)，v=√(5/53)，平方距为 53(1−u−v)²。
    assert_eq!(value.source_root_count(), 2);
    assert_eq!(ratio(value.source_radicand(0).unwrap()), (2, 53));
    assert_eq!(ratio(value.source_radicand(1).unwrap()), (5, 53));
    for (mask, term) in [60, -106, -106, 106].into_iter().enumerate() {
        coefficient(value, Constant, mask, (term, 1));
    }
    for (axis, k) in [7, 2].into_iter().enumerate() {
        coefficient(result.left()[axis], Constant, 0, (0, 1));
        coefficient(result.left()[axis], Constant, 1, (k, 1));
        coefficient(result.right()[axis], Constant, 0, (k, 1));
        coefficient(result.right()[axis], Constant, 1, (-k, 1));
    }
    assert_eq!(result.distance_nm().compare_integer_nm(3).unwrap(), Greater);
    assert_eq!(result.distance_nm().compare_integer_nm(4).unwrap(), Less);
}

#[test]
fn clipped_quadratic_endpoint_produces_nested_radial_foot() {
    let disk = union_disks(&[Disk { center: point(0, 0), diameter_nm: 4 }]).unwrap();
    let left = segment([1, 0], [1, 3]).difference_region(&disk).unwrap();
    let right = wire(DirectedFragment::Arc { start: [4, 0], end: [3, -1], center: [4, -1], direction: Counterclockwise });
    let result = nearest_points(W(&left), W(&right)).unwrap().unwrap();
    expect_ratio(result.left()[0], 1, 1);
    assert_eq!(ratio(result.left()[1].source_radicand(0).unwrap()), (3, 1));
    coefficient(result.left()[1], Constant, 1, (1, 1));
    let squared = result.squared_distance();
    // T=13+2√3，平方距 T+1−2√T。
    assert_eq!(squared.source_root_count(), 1);
    assert_eq!(ratio(squared.source_radicand(0).unwrap()), (3, 1));
    coefficient(squared, Constant, 0, (14, 1));
    coefficient(squared, Constant, 1, (2, 1));
    coefficient(squared, Weight, 0, (-2, 1));
    for x in [squared, result.right()[0], result.right()[1]] {
        coefficient(x, Radicand, 0, (13, 1));
        coefficient(x, Radicand, 1, (2, 1));
    }
    // F=(4,-1)+(-3,1+√3)√T/T。
    let [x, y] = result.right();
    coefficient(x, Constant, 0, (52, 1));
    coefficient(x, Constant, 1, (8, 1));
    coefficient(x, Weight, 0, (-3, 1));
    coefficient(y, Constant, 0, (-13, 1));
    coefficient(y, Constant, 1, (-2, 1));
    coefficient(y, Weight, 0, (1, 1));
    coefficient(y, Weight, 1, (1, 1));
    for axis in [x, y] {
        coefficient(axis, Denominator, 0, (13, 1));
        coefficient(axis, Denominator, 1, (2, 1));
    }
}

#[test]
fn line_arc_contact_keeps_positive_quadratic_branch() {
    let arc = wire(DirectedFragment::Arc {
        start: [2, 0], end: [-2, 0], center: [0, 0], direction: Counterclockwise,
    });
    let line = segment([0, 1], [2, 1]);
    let result = nearest_points(W(&line), W(&arc)).unwrap().unwrap();
    expect_ratio(result.squared_distance(), 0, 1);

    // x²+y²=4 与 y=1 给出 x²=3，闭线段的 x≥0 只保留正根。
    for [x, y] in [result.left(), result.right()] {
        expect_ratio(y, 1, 1);
        assert_eq!(x.source_root_count(), 0);
        coefficient(x, Constant, 0, (0, 1));
        let (weight, weight_den) = ratio(x.coefficient(Weight, 0).unwrap());
        let (inner, inner_den) = ratio(x.coefficient(Radicand, 0).unwrap());
        let (divisor, divisor_den) = ratio(x.coefficient(Denominator, 0).unwrap());
        assert!(weight > 0 && inner > 0 && divisor > 0);
        assert_eq!(weight.pow(2) * inner * divisor_den.pow(2), 3 * weight_den.pow(2) * inner_den * divisor.pow(2));
    }
}

#[test]
fn real_zero_contacts_containment_and_hole_wall() {
    let a = segment([0, 0], [4, 4]);
    let b = segment([0, 3], [4, 0]);
    let crossing = nearest_points(W(&a), W(&b)).unwrap().unwrap();
    expect_ratio(crossing.squared_distance(), 0, 1);
    for axis in crossing.left().into_iter().chain(crossing.right()) { expect_ratio(axis, 12, 7); }
    let shared = segment([1, 1], [2, 2]);
    let result = nearest_points(W(&a), W(&shared)).unwrap().unwrap();
    expect_ratio(result.squared_distance(), 0, 1);
    let p = result.left().map(scalar_ratio).map(|(a, b)| a / b);
    assert!([[1, 1], [2, 2]].contains(&p));
    expect_point(result.right(), p);

    let outer = Region::rectangle([-10, -10], [10, 10]).unwrap();
    let inner = Region::rectangle([-2, -2], [2, 2]).unwrap();
    let material = nearest_points(R(&outer), R(&inner)).unwrap().unwrap();
    expect_ratio(material.squared_distance(), 0, 1);
    let p = material.left().map(scalar_ratio).map(|(a, b)| a / b);
    assert!(p.into_iter().all(|x| (-2..=2).contains(&x)));
    expect_point(material.right(), p);
    expect_pair(&nearest_points(P(point(3, -2)), R(&outer)).unwrap().unwrap(), 0, [3, -2], [3, -2]);

    let cable = segment([0, 0], [1, 0]);
    let inside = nearest_points(W(&cable), R(&outer)).unwrap().unwrap();
    expect_ratio(inside.squared_distance(), 0, 1);
    let p = inside.left().map(scalar_ratio).map(|(a, b)| a / b);
    assert!([[0, 0], [1, 0]].contains(&p));
    expect_point(inside.right(), p);
    let holed = difference(&outer, &inner).unwrap();
    expect_pair(&nearest_points(P(point(1, 0)), R(&holed)).unwrap().unwrap(), 1, [1, 0], [2, 0]);
    expect_pair(&nearest_points(R(&holed), W(&cable)).unwrap().unwrap(), 1, [2, 0], [1, 0]);
    let square = Region::rectangle([0, 0], [1, 1]).unwrap();
    let inside_hole = nearest_points(R(&square), R(&holed)).unwrap().unwrap();
    expect_ratio(inside_hole.squared_distance(), 1, 1);
    let p = inside_hole.left().map(scalar_ratio).map(|(a, b)| a / b);
    let q = inside_hole.right().map(scalar_ratio).map(|(a, b)| a / b);
    assert!(p.into_iter().all(|x| (0..=1).contains(&x)));
    assert!(q.contains(&2));
    assert_eq!((p[0] - q[0]).pow(2) + (p[1] - q[1]).pow(2), 1);
}

#[test]
fn index_matches_independent_interval_oracle() {
    let segment_families = [
        (0..25).map(|i: i32| [i * 12, i % 4 * 7, i % 4 * 7 + 6]).collect::<Vec<_>>(),
        (0..32).map(|i: i32| [i * 10 + 5, 100 - i % 5 * 8, 103 - i % 5 * 8]).collect(),
    ];
    let sets = segment_families.each_ref().map(|segments| {
        let fragments: Vec<_> = segments.iter().map(|&[x, lo, hi]| {
            [DirectedFragment::Segment { start: [x, lo], end: [x, hi] }]
        }).collect();
        let contours: Vec<_> = fragments.iter().map(|fragments| DirectedContour { fragments, closure: ContourClosure::Open }).collect();
        WireSet::from_directed_contours(&contours).unwrap()
    });
    // 独立参考只做整数区间夹取，穷举这个有界小例中的真实端点与每对竖直段的最近纵坐标。
    let mut expected = i32::MAX;
    for &[ax, al, ah] in &segment_families[0] {
        for &[bx, bl, bh] in &segment_families[1] {
            let min_y = (bl - ah).max(al - bh).max(0);
            expected = expected.min((ax - bx).pow(2) + min_y.pow(2));
        }
    }
    let result = nearest_points(W(&sets[0]), W(&sets[1])).unwrap().unwrap();
    expect_ratio(result.squared_distance(), expected.into(), 1);
    let p = result.left().map(scalar_ratio).map(|(x, d)| x / d);
    let q = result.right().map(scalar_ratio).map(|(x, d)| x / d);
    for (family, [x, y]) in segment_families.iter().zip([p, q]) {
        assert!(family.iter().any(|&[ax, lo, hi]| x == ax.into() && (i128::from(lo)..=i128::from(hi)).contains(&y)));
    }
    assert_eq!((p[0] - q[0]).pow(2) + (p[1] - q[1]).pow(2), i128::from(expected));
}

#[test]
fn indexed_arc_extremum_is_in_its_box() {
    let arc = [DirectedFragment::Arc { start: [9, 0], end: [-9, 0], center: [0, 0], direction: Counterclockwise }];
    let upper = [DirectedFragment::Segment { start: [-1, 12], end: [1, 12] }];
    let wire = WireSet::from_directed_contours(&[arc.as_slice(), upper.as_slice()].map(|fragments| {
        DirectedContour { fragments, closure: ContourClosure::Open }
    })).unwrap();
    expect_pair(&nearest_points(P(point(0, 10)), W(&wire)).unwrap().unwrap(), 1, [0, 10], [0, 9]);
}

#[test]
fn empty_and_cancelled_are_distinct() {
    let empty = WireSet::from_directed_contours(&[]).unwrap();
    let p = P(point(0, 0));
    assert!(nearest_points(W(&empty), p).unwrap().is_none());
    assert!(nearest_points(p, W(&empty)).unwrap().is_none());
    let state = CancellationState::new();
    state.request_cancel();
    assert_eq!(nearest_points_with_cancel(W(&empty), p, state.token()).err().unwrap().code, ErrorCode::Cancelled);
}
