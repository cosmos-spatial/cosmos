use cosmos_api::{
    ArcDirection, CancellationState, ErrorCode, IntegerSign, Point, QuadraticBranch, RawPoint32, Region,
    RegionComponentKind, RegionCoordinate, RegionGeometry, RegionPointLocation, RegionRational,
    RegionSimilarity, SimilarityOrientation::{Preserving, Reversing}, SimilarityRational,
    difference, intersect, symmetric_difference, unite, union_disks, Disk,
};

fn point(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn disk(x: i32, y: i32, diameter_nm: u32) -> Region {
    union_disks(&[Disk { center: point(x, y), diameter_nm }]).unwrap()
}

fn integer(n: i64) -> (IntegerSign, [u32; 2]) {
    let sign = if n == 0 { IntegerSign::Zero } else if n < 0 { IntegerSign::Negative } else { IntegerSign::Positive };
    let n = n.unsigned_abs();
    (sign, [n as u32, (n >> 32) as u32])
}

fn fraction<'a>(n: i64, den: &'a [u32], store: &'a mut [u32; 2]) -> SimilarityRational<'a> {
    let (sign, words) = integer(n);
    *store = words;
    let len = (64u32 - n.unsigned_abs().leading_zeros()).div_ceil(32) as usize;
    SimilarityRational { sign, numerator: &store[..len], denominator: den }
}

fn small_rational(value: RegionRational<'_>) -> (i64, u64) {
    let mag = |words: &[u32]| match words {
        [] => 0,
        [a] => u64::from(*a),
        [a, b] => (u64::from(*b) << 32) | u64::from(*a),
        _ => panic!("该参考值使用窄幅值"),
    };
    let n = i64::try_from(mag(value.numerator_limbs())).unwrap();
    let n = if matches!(value.sign(), IntegerSign::Negative) { -n } else { n };
    (n, mag(value.denominator_limbs()))
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Axis((i64, u64), Option<(bool, (i64, u64))>);

fn axis(v: RegionCoordinate<'_>) -> Axis {
    Axis(small_rational(v.center()), v.radical().map(|(sign, value)| {
        (matches!(sign, QuadraticBranch::Positive), small_rational(value))
    }))
}

fn points(region: &Region) -> Vec<[Axis; 2]> {
    (0..region.point_count()).map(|i| region.point(i).unwrap().0.map(axis)).collect()
}

fn whole(n: i64) -> Axis { Axis((n, 1), None) }

#[test]
fn pad_difference_preserves_sub_nanometre_relation_at_tangency() {
    let pad = disk(0, 0, 20);
    let base = disk(0, 0, 2);
    let zero = SimilarityRational { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] };
    let one = SimilarityRational { sign: IntegerSign::Positive, numerator: &[1], denominator: &[1] };
    for (numerator, holes) in [(4499, 1), (4501, 0)] {
        let mut storage = [0; 2];
        let dx = fraction(numerator, &[500], &mut storage);
        let drill = base.transform(RegionSimilarity::from_limbs([one, zero], [dx, zero], Preserving)).unwrap();
        let result = difference(&pad, &drill).unwrap();
        let count = (0..result.component_count()).filter(|&i| result.component(i).unwrap().kind == RegionComponentKind::Hole).count();
        assert_eq!(count, holes);
        assert_eq!(result.walk_count(), holes + 1);
        assert!((0..result.edge_count()).any(|i| matches!(
            result.edge(i).unwrap().geometry,
            RegionGeometry::Arc { h, direction: ArcDirection::Clockwise, .. } if small_rational(h) == (numerator, 500),
        )));
    }
}

fn root(n: i64, positive: bool, radicand: i64) -> Axis {
    Axis((n, 1), Some((positive, (radicand, 1))))
}

fn round_trip(source: &Region, new: &Region) {
    assert_eq!(points(source), points(new));
    assert_eq!(source.edge_count(), new.edge_count());
    assert_eq!(source.walk_count(), new.walk_count());
    assert_eq!(source.component_count(), new.component_count());
    for id in 0..source.edge_count() {
        let [a, b] = [source.edge(id).unwrap(), new.edge(id).unwrap()];
        assert_eq!((a.endpoints, a.successor, a.walk, a.left_component, a.right_component),
            (b.endpoints, b.successor, b.walk, b.left_component, b.right_component));
    }
    assert!(symmetric_difference(source, new).unwrap().is_empty());
}

#[test]
fn similarity_two_quadratic_intersections_and_xor_full_circles() {
    let [p, q] = [disk(0, 0, 4), disk(2, 0, 4)];
    let [intersection, xor] = [intersect(&p, &q).unwrap(), symmetric_difference(&p, &q).unwrap()];
    let map = RegionSimilarity::from_integers([1, 1], [0, 0], Preserving);
    let image = intersection.transform(map).unwrap();
    assert_eq!(points(&image), [
        [root(1, false, 3), root(1, true, 3)], [root(1, true, 3), root(1, false, 3)],
    ]);
    assert_eq!(image.edge_count(), 2);
    for i in 0..image.edge_count() {
        let RegionGeometry::Arc { radius_squared, .. } = image.edge(i).unwrap().geometry else {
            panic!("圆交只含解析圆弧");
        };
        assert_eq!(small_rational(radius_squared), (8, 1));
    }

    let image = xor.transform(map).unwrap();
    assert_eq!((image.point_count(), image.edge_count(), image.walk_count()), (6, 8, 2));
    let coordinates = points(&image);
    for positive in [false, true] {
        assert!(coordinates.contains(&[root(0, positive, 8), whole(0)]));
        assert!(coordinates.contains(&[root(2, positive, 8), whole(2)]));
    }
    let transformed_disks = [p.transform(map).unwrap(), q.transform(map).unwrap()];
    let combined = symmetric_difference(&transformed_disks[0], &transformed_disks[1]).unwrap();
    round_trip(&image, &combined);
}

#[test]
fn similarity_tangent_disks_merge_two_fresh_anchor_identities() {
    let [a, b] = [disk(0, 0, 4), disk(0, 4, 4)];
    let source = unite(&a, &b).unwrap();
    assert_eq!((source.point_count(), source.edge_count()), (5, 6));
    let image = source.transform(RegionSimilarity::from_integers([0, 1], [0, 0], Preserving)).unwrap();
    assert_eq!(points(&image), [[whole(-6), whole(0)], [whole(-2), whole(0)], [whole(2), whole(0)]]);
    assert_eq!((image.edge_count(), image.walk_count(), image.component_count()), (4, 2, 3));
    assert_eq!(image.locate(point(-2, 0)).unwrap(), RegionPointLocation::Boundary);
    let inverse = RegionSimilarity::from_integers([0, -1], [0, 0], Preserving);
    round_trip(&source, &image.transform(inverse).unwrap());
}

#[test]
fn similarity_fractional_translation_reorders_primitive_line_keys() {
    let zero = SimilarityRational { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] };
    let half = SimilarityRational { sign: IntegerSign::Positive, numerator: &[1], denominator: &[2] };
    let one = SimilarityRational { denominator: &[1], ..half };
    let source = Region::rectangle([0, 0], [1, 2]).unwrap().transform(
        RegionSimilarity::from_limbs([half, zero], [zero; 2], Preserving),
    ).unwrap();
    let output = source.transform(RegionSimilarity::from_limbs([one, zero], [half, zero], Preserving)).unwrap();
    let verticals = |region: &Region| {
        (0..region.edge_count()).filter_map(|edge| {
            let edge = region.edge(edge).unwrap();
            match edge.geometry {
                RegionGeometry::Segment { b, .. } if matches!(b.sign(), IntegerSign::Zero) =>
                    Some(axis(region.point(edge.endpoints[0]).unwrap().0[0])),
                _ => None,
            }
        }).collect::<Vec<_>>()
    };
    assert_eq!(verticals(&source), [whole(0), Axis((1, 2), None)]);
    assert_eq!(verticals(&output), [whole(1), Axis((1, 2), None)]);
}

#[test]
fn similarity_positive_scale_reuses_wide_arithmetic_on_lens_radicals() {
    let zero = SimilarityRational { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] };
    let positive = |numerator, denominator| SimilarityRational { sign: IntegerSign::Positive, numerator, denominator };
    let scale = |a| RegionSimilarity::from_limbs([a, zero], [zero; 2], Preserving);
    let lens = intersect(&disk(0, 0, 4), &disk(2, 0, 4)).unwrap();
    let wide = lens.transform(scale(positive(&[0, 0, 1], &[1]))).unwrap();
    let half = wide.transform(scale(positive(&[1], &[2]))).unwrap();
    let twice = half.transform(RegionSimilarity::from_integers([2, 0], [0, 0], Preserving)).unwrap();
    for index in 0..2 {
        for (region, x, radicand) in [
            (&half, &[0, 0x8000_0000][..], &[0, 0, 0, 0xc000_0000][..]),
            (&twice, &[0, 0, 1][..], &[0, 0, 0, 0, 3][..]),
        ] {
            let [x_axis, y_axis] = region.point(index).unwrap().0;
            assert_eq!(x_axis.center().numerator_limbs(), x);
            assert_eq!(x_axis.center().denominator_limbs(), &[1]);
            assert_eq!(small_rational(y_axis.center()), (0, 1));
            let (branch, b) = y_axis.radical().unwrap();
            assert_eq!(matches!(branch, QuadraticBranch::Positive), index == 1);
            assert_eq!(b.numerator_limbs(), radicand);
            assert_eq!(b.denominator_limbs(), &[1]);
        }
    }
}

#[test]
fn similarity_wide_exact_and_empty_validation() {
    let one = SimilarityRational { sign: IntegerSign::Positive, numerator: &[1], denominator: &[1] };
    let zero = SimilarityRational { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] };
    let limbs = [1, 0, 0, 0, 1];
    let large = SimilarityRational { numerator: &limbs, ..one };
    let reciprocal = SimilarityRational { denominator: &limbs, ..one };
    let source = disk(0, 0, 8);
    let image = source.transform(RegionSimilarity::from_limbs([large, zero], [zero; 2], Preserving)).unwrap();
    assert_eq!(image.point(1).unwrap().0[0].center().numerator_limbs(), &[4, 0, 0, 0, 4]);
    let result = image.transform(RegionSimilarity::from_limbs([reciprocal, zero], [zero; 2], Preserving)).unwrap();
    drop(image);
    round_trip(&source, &result);

    let empty = Region::from_directed_boundaries(&[]).unwrap();
    let bad = SimilarityRational { numerator: &[2], denominator: &[2], ..one };
    assert_eq!(empty.transform(RegionSimilarity::from_limbs([bad, zero], [zero; 2], Preserving)).err().unwrap().code,
        ErrorCode::ContractMismatch);
    assert_eq!(empty.transform(RegionSimilarity::from_integers([0, 0], [0, 0], Preserving)).err().unwrap().code,
        ErrorCode::ContractMismatch);
    let origin = empty.transform(RegionSimilarity::from_limbs([large, zero], [zero; 2], Reversing)).unwrap();
    assert!(origin.is_empty());
    assert_eq!(origin.component_count(), 1);

    let state = CancellationState::new();
    state.request_cancel();
    assert_eq!(source.transform_with_cancel(RegionSimilarity::translation(1, 1), state.token()).err().unwrap().code,
        ErrorCode::Cancelled);
}

#[test]
fn similarity_preserves_a_single_arc_with_endpoints_in_different_quadratic_fields() {
    let source = intersect(&disk(0, 0, 10), &Region::rectangle([1, 0], [2, 8]).unwrap()).unwrap();
    assert_eq!(points(&source), [
        [whole(1), whole(0)], [whole(1), root(0, true, 24)],
        [whole(2), whole(0)], [whole(2), root(0, true, 21)],
    ]);
    let g = RegionSimilarity::from_integers([0, 1], [0, 0], Preserving);
    let rotated = source.transform(g).unwrap();
    assert_eq!(points(&rotated), [
        [root(0, false, 24), whole(1)], [root(0, false, 21), whole(2)],
        [whole(0), whole(1)], [whole(0), whole(2)],
    ]);
    let arcs: Vec<_> = (0..rotated.edge_count()).filter_map(|i| {
        let edge = rotated.edge(i).unwrap();
        matches!(edge.geometry, RegionGeometry::Arc { .. }).then_some(edge.endpoints)
    }).collect();
    assert_eq!(arcs, [[1, 0]]);
    let inverse = RegionSimilarity::from_integers([0, -1], [0, 0], Preserving);
    round_trip(&source, &rotated.transform(inverse).unwrap());
}

#[test]
fn similarity_inverse_checks_nontrivial_quadratic_rebasing() {
    let source = intersect(&disk(0, 0, 4), &disk(2, 0, 4)).unwrap();
    let image = source.transform(RegionSimilarity::from_integers([3, 4], [0, 0], Preserving)).unwrap();
    assert_eq!(points(&image), [
        [root(3, false, 48), root(4, true, 27)],
        [root(3, true, 48), root(4, false, 27)],
    ]);
    let zero = SimilarityRational { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] };
    let mut a = [0; 2];
    let mut b = [0; 2];
    let inverse = RegionSimilarity::from_limbs(
        [fraction(3, &[25], &mut a), fraction(-4, &[25], &mut b)], [zero; 2], Preserving,
    );
    round_trip(&source, &image.transform(inverse).unwrap());
}

#[test]
fn similarity_named_radius_five_disk_integer_translation() {
    let source = disk(0, 0, 10);
    let moved = source.transform(RegionSimilarity::translation(2, -3)).unwrap();
    let reference = disk(2, -3, 10);
    assert_eq!(points(&moved), [[whole(-3), whole(-3)], [whole(7), whole(-3)]]);
    assert_eq!((moved.edge_count(), moved.walk_count(), moved.component_count()), (2, 1, 2));
    for id in 0..moved.edge_count() {
        let edge = moved.edge(id).unwrap();
        let RegionGeometry::Arc { h, k, radius_squared, direction } = edge.geometry else {
            panic!("圆盘平移仍由解析圆弧构成");
        };
        assert_eq!([small_rational(h), small_rational(k), small_rational(radius_squared)],
            [(2, 1), (-3, 1), (25, 1)]);
        assert!(matches!(direction, ArcDirection::Counterclockwise));
        assert_eq!(edge.endpoints, [id, 1 - id]);
        assert_eq!((edge.successor, edge.left_component, edge.right_component), (1 - id, 1, 0));
    }
    assert_eq!(moved.locate(point(2, -3)).unwrap(), RegionPointLocation::Interior);
    round_trip(&reference, &moved);
}
