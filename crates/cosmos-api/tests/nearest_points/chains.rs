use super::*;
use cosmos_api::{AlgebraicRegion, DistanceGeometry::{RegionPoint as RP, WirePoint as WP},
    OffsetDistanceOperands::{Both, OffsetLeft, OffsetRight}, OffsetNearestCoordinate::{Original, Shifted},
    OffsetNearestPoints, OffsetSquaredDistance, WirePoint, intersect, intersect_ordinary, nearest_offset_points,
    nearest_offset_points_with_cancel, unite};

#[test]
fn ordinary_wire_intersection_is_a_direct_measurement_point() {
    let result = {
        let a = segment([0, 0], [4, 4]);
        let b = segment([0, 3], [4, 0]);
        let intersection = a.intersect_ordinary(&b).unwrap();
        let p = WP(intersection.isolated_points().point(0).unwrap());
        let vertical = segment([0, -3], [0, 3]);
        let distance = nearest_points(p, W(&vertical)).unwrap().unwrap();
        expect_ratio(distance.squared_distance(), 144, 49);
        expect_ratio(distance.left()[0], 12, 7);
        expect_ratio(distance.left()[1], 12, 7);
        expect_ratio(distance.right()[0], 0, 1);
        expect_ratio(distance.right()[1], 12, 7);
        nearest_points(P(point(0, 0)), p).unwrap().unwrap()
    };
    expect_point(result.left(), [0, 0]);
    for coordinate in result.right() { expect_ratio(coordinate, 12, 7); }
    expect_ratio(result.squared_distance(), 288, 49);
}

#[test]
fn ordinary_region_intersection_reenters_inside_hole_and_arc_cases() {
    let disk = |x| union_disks(&[Disk { center: point(x, 0), diameter_nm: 4 }]).unwrap();
    let a = disk(0);
    let b = disk(2);
    let lens = intersect(&a, &b).unwrap();
    let outer = Region::rectangle([-3, -3], [5, 3]).unwrap();
    let outside = difference(&outer, &unite(&a, &b).unwrap()).unwrap();
    let intersection = intersect_ordinary(&lens, &outside).unwrap();
    let p = RP(intersection.isolated_points().point(1).unwrap());
    let centered = Region::rectangle([-2, -2], [2, 2]).unwrap();
    let contained = nearest_points(p, R(&centered)).unwrap().unwrap();
    expect_ratio(contained.squared_distance(), 0, 1);
    for [x, y] in [contained.left(), contained.right()] {
        expect_ratio(x, 1, 1);
        assert_eq!(ratio(y.source_radicand(0).unwrap()), (3, 1));
        coefficient(y, Constant, 1, (1, 1));
    }
    let ring = difference(&outer, &a).unwrap();
    for material in [&a, &ring] {
        let on_circle = nearest_points(R(material), p).unwrap().unwrap();
        expect_ratio(on_circle.squared_distance(), 0, 1);
        for [x, y] in [on_circle.left(), on_circle.right()] {
            expect_ratio(x, 1, 1);
            coefficient(y, Constant, 1, (1, 1));
        }
    }
    let frame = difference(&outer, &centered).unwrap();
    let hole = nearest_points(R(&frame), p).unwrap().unwrap();
    expect_point(hole.left(), [1, 2]);
    coefficient(hole.squared_distance(), Constant, 0, (7, 1));
    coefficient(hole.squared_distance(), Constant, 1, (-4, 1));
    let arc = wire(DirectedFragment::Arc { start: [4, 0], end: [3, -1], center: [4, -1], direction: Counterclockwise });
    let radial = nearest_points(W(&arc), p).unwrap().unwrap();
    expect_ratio(radial.right()[0], 1, 1);
    coefficient(radial.right()[1], Constant, 1, (1, 1));
    let squared = radial.squared_distance();
    // 独立公式 14+2√3−2√(13+2√3)，足点并非圆弧端点。
    coefficient(squared, Constant, 0, (14, 1));
    coefficient(squared, Constant, 1, (2, 1));
    coefficient(squared, Weight, 0, (-2, 1));
    coefficient(squared, Radicand, 0, (13, 1));
    coefficient(squared, Radicand, 1, (2, 1));
    assert_eq!(radial.distance_nm().compare_integer_nm(4).unwrap(), Less);
    assert_eq!(radial.distance_nm().compare_integer_nm(3).unwrap(), Greater);
}

#[test]
fn independently_assembled_point_checks_its_two_coordinate_domains() {
    let arc = wire(DirectedFragment::Arc {
        start: [2, 0], end: [-2, 0], center: [0, 0], direction: Counterclockwise,
    });
    let diagonal = arc.intersect_ordinary(&segment([0, 0], [2, 2])).unwrap();
    let vertical = arc.intersect_ordinary(&segment([1, 0], [1, 2])).unwrap();
    let q = diagonal.isolated_points().point(0).unwrap();
    let p = vertical.isolated_points().point(0).unwrap();
    let bad = WP(WirePoint([q.0[0], p.0[1]]));
    assert_eq!(nearest_points(bad, P(point(0, 0))).err().unwrap().code, ErrorCode::ContractMismatch);
    let empty_wire = WireSet::from_directed_contours(&[]).unwrap();
    assert!(nearest_points(bad, W(&empty_wire)).unwrap().is_none());
    let empty = Region::from_directed_boundaries(&[]).unwrap();
    let empty = AlgebraicRegion::offset_region(&empty, 1).unwrap();
    assert!(nearest_offset_points(OffsetLeft(&empty, bad)).unwrap().is_none());
    let contact = nearest_points(W(&arc), WP(p)).unwrap().unwrap();
    assert_eq!(contact.distance_nm().compare_integer_nm(0).unwrap(), Equal);
    expect_ratio(contact.left()[0], 1, 1);
    expect_ratio(contact.right()[0], 1, 1);
    expect_signed_root(contact.right()[1], 0, 1, 3, 1);
    let two_roots = nearest_points(WP(q), WP(p)).unwrap().unwrap();
    // (√2−1)² + (√2−√3)² = 8−2√2−2√6。
    assert_eq!(two_roots.distance_nm().compare_integer_nm(0).unwrap(), Greater);
    assert_eq!(two_roots.distance_nm().compare_integer_nm(1).unwrap(), Less);
}

#[test]
fn sloped_disk_offset_measures_directly_to_original_pad() {
    let result = {
        let source = [[0, 0], [10, 0], [10, 10]];
        let vertices = source.map(|[x, y]| point(x, y));
        let compact = AlgebraicRegion::offset_convex_polygon(&vertices, 1).unwrap();
        assert!(compact.try_to_region().unwrap().is_none());
        assert_eq!(compact.disk_offset_measurement_radius_nm(), Some(1));
        let pad = union_disks(&[Disk { center: point(4, 8), diameter_nm: 2 }]).unwrap();
        let forward = nearest_offset_points(OffsetLeft(&compact, R(&pad))).unwrap().unwrap();
        check_sloped_pad(&forward, false);

        let fragments = core::array::from_fn::<_, 3, _>(|i| DirectedFragment::Segment {
            start: source[i], end: source[(i + 1) % source.len()],
        });
        let ordinary = Region::from_directed_boundaries(&[&fragments]).unwrap();
        let offset = AlgebraicRegion::offset_region(&ordinary, 1).unwrap();
        drop(ordinary);
        assert!(offset.try_to_region().unwrap().is_none());
        let inside = nearest_offset_points(OffsetLeft(&offset, P(point(5, 6)))).unwrap().unwrap();
        assert!(matches!(inside.squared_distance(), OffsetSquaredDistance::Zero));
        for p in [inside.left(), inside.right()] { expect_original(p, [5, 6]); }
        nearest_offset_points(OffsetRight(R(&pad), &offset)).unwrap().unwrap()
    };
    check_sloped_pad(&result, true);
}

fn check_sloped_pad(result: &OffsetNearestPoints, reversed: bool) {
    // 两条活动法线间的距离为 2√2−2 nm。两侧最近点都位于真片段内部。
    assert_eq!(result.distance_nm().compare_integer_nm(0).unwrap(), Greater);
    assert_eq!(result.distance_nm().compare_integer_nm(1).unwrap(), Less);
    assert_eq!(result.distance_nm().compare_integer_nm(u64::MAX).unwrap(), Less);
    let [mut offset, mut pad] = [result.left(), result.right()];
    if reversed { core::mem::swap(&mut offset, &mut pad); }
    let OffsetSquaredDistance::Offset { source_squared_distance, radius_nm: 1 } = result.squared_distance() else {
        panic!("正距应保留精确的源平方距和外扩半径");
    };
    expect_signed_root(source_squared_distance, 9, -4, 2, 1);
    for (axis, (offset, pad)) in offset.into_iter().zip(pad).enumerate() {
        let Original(pad) = pad else { panic!("普通圆焊盘一侧在原最近点"); };
        let Shifted { origin, toward, source_squared_distance, radius_nm: 1 } = offset else {
            panic!("外扩见证须沿对应源最近点的单位法线移出");
        };
        expect_ratio(origin, 6, 1);
        for axis_value in [toward, pad] {
            let (base, sign) = if axis == 0 { (4, 1) } else { (8, -1) };
            expect_signed_root(axis_value, base, sign, 2, 2);
        }
        expect_signed_root(source_squared_distance, 9, -4, 2, 1);
    }
}

/// 验证值等于 `constant + signed_weight * sqrt(radicand) / scale`。
fn expect_signed_root(value: AlgebraicScalarView<'_>, constant: i128, signed_weight: i128, radicand: i128, scale: i128) {
    let denominator = ratio(value.coefficient(Denominator, 0).unwrap());
    let (c, cd) = ratio(value.coefficient(Constant, 0).unwrap());
    assert_eq!(c * denominator.1, constant * cd * denominator.0);
    assert_eq!(value.source_root_count(), 1);
    let (weight, wd) = ratio(value.coefficient(Constant, 1).unwrap());
    let (root, rd) = ratio(value.source_radicand(0).unwrap());
    assert_eq!(weight.signum(), signed_weight.signum());
    assert_eq!(weight.pow(2) * root * denominator.1.pow(2) * scale.pow(2), signed_weight.pow(2) * radicand * rd * wd.pow(2) * denominator.0.pow(2));
}

fn expect_original(p: [cosmos_api::OffsetNearestCoordinate<'_>; 2], expected: [i128; 2]) {
    for (axis, expected) in p.into_iter().zip(expected) {
        let Original(value) = axis else { panic!("该见证应取真实的普通坐标"); };
        expect_ratio(value, expected, 1);
    }
}

#[test]
fn offset_intersection_and_hole_keep_real_material() {
    let shell = Region::rectangle([-15, -15], [15, 15]).unwrap();
    let hole = Region::rectangle([-10, -10], [10, 10]).unwrap();
    let ring = difference(&shell, &hole).unwrap();
    let offset = AlgebraicRegion::offset_region(&ring, 2).unwrap();
    let wire = segment([0, 0], [1, 0]);
    let measured = nearest_offset_points(OffsetLeft(&offset, W(&wire))).unwrap().unwrap();
    assert_eq!(measured.distance_nm().compare_integer_nm(7).unwrap(), Equal);
    expect_original(measured.right(), [1, 0]);
    let p = P(point(8, 0));
    let tangent = nearest_offset_points(OffsetRight(p, &offset)).unwrap().unwrap();
    assert_eq!(tangent.distance_nm().compare_integer_nm(0).unwrap(), Equal);
    for point in [tangent.left(), tangent.right()] { expect_original(point, [8, 0]); }
    let full = AlgebraicRegion::offset_region(&shell, 1).unwrap();
    let inside = nearest_offset_points(OffsetLeft(&full, p)).unwrap().unwrap();
    for point in [inside.left(), inside.right()] { expect_original(point, [8, 0]); }
}

#[test]
fn two_offsets_handle_contact_and_shifted_overlap() {
    let compact = |x: i32, r| AlgebraicRegion::offset_convex_polygon(
        &[[x, 0], [x + 4, 0], [x + 4, 4], [x, 4]].map(|[x, y]| point(x, y)), r,
    ).unwrap();
    let a = compact(0, 1);
    let b = compact(7, 1);
    let apart = nearest_offset_points(Both(&a, &b)).unwrap().unwrap();
    assert_eq!(apart.distance_nm().compare_integer_nm(1).unwrap(), Equal);
    for (side, origin_x, target_x) in [(apart.left(), 4, 7), (apart.right(), 7, 4)] {
        let Shifted { origin, toward, source_squared_distance, radius_nm: 1 } = side[0] else {
            panic!("两份分离外扩都应沿源最近线段移出");
        };
        expect_ratio(origin, origin_x, 1);
        expect_ratio(toward, target_x, 1);
        expect_ratio(source_squared_distance, 9, 1);
    }
    let c = compact(7, 2);
    let touch = nearest_offset_points(Both(&a, &c)).unwrap().unwrap();
    assert_eq!(touch.distance_nm().compare_integer_nm(0).unwrap(), Equal);
    for side in [touch.left(), touch.right()] {
        let Shifted { origin, toward, source_squared_distance, radius_nm: 1 } = side[0] else {
            panic!("两份外扩只接触时，原左点须沿连线移动至公共点");
        };
        expect_ratio(origin, 4, 1);
        expect_ratio(toward, 7, 1);
        expect_ratio(source_squared_distance, 9, 1);
    }
    let wide = compact(0, 4);
    let common = nearest_offset_points(Both(&wide, &b)).unwrap().unwrap();
    assert_eq!(common.distance_nm().compare_integer_nm(0).unwrap(), Equal);
    for point in [common.left(), common.right()] {
        let Original(x) = point[0] else { panic!("右源最近点已经在左外扩内"); };
        expect_ratio(x, 7, 1);
    }
    let zero = compact(0, 0);
    let d0 = nearest_offset_points(Both(&zero, &zero)).unwrap().unwrap();
    assert_eq!(d0.distance_nm().compare_integer_nm(0).unwrap(), Equal);
    assert!(d0.left().into_iter().chain(d0.right()).all(|axis| matches!(axis, Original(_))));
}

#[test]
fn offset_measurement_distinguishes_empty_domain_and_cancellation() {
    let p = P(point(0, 0));
    let empty = Region::from_directed_boundaries(&[]).unwrap();
    let empty = AlgebraicRegion::offset_region(&empty, 7).unwrap();
    assert_eq!(empty.disk_offset_measurement_radius_nm(), Some(7));
    assert!(nearest_offset_points(OffsetLeft(&empty, p)).unwrap().is_none());
    let inner = AlgebraicRegion::inset_convex_polygon(&[
        point(0, 0), point(10, 0), point(10, 10), point(0, 10),
    ], 1).unwrap();
    assert_eq!(inner.disk_offset_measurement_radius_nm(), None);
    assert_eq!(nearest_offset_points(OffsetLeft(&inner, p)).err().unwrap().code, ErrorCode::ContractMismatch);
    let empty_wire = WireSet::from_directed_contours(&[]).unwrap();
    assert_eq!(nearest_offset_points(OffsetLeft(&inner, W(&empty_wire))).err().unwrap().code, ErrorCode::ContractMismatch);
    let cancel = CancellationState::new();
    cancel.request_cancel();
    assert_eq!(nearest_offset_points_with_cancel(OffsetRight(p, &empty), cancel.token()).err().unwrap().code,
        ErrorCode::Cancelled);
    assert_eq!(nearest_offset_points_with_cancel(OffsetLeft(&inner, W(&empty_wire)), cancel.token()).err().unwrap().code,
        ErrorCode::Cancelled);
}

#[test]
fn only_zero_radius_outset_publishes_offset_measurement_eligibility() {
    use cosmos_api::{AlgebraicPointLocation::{Boundary, Exterior, Interior}, ConvexInset, symmetric_difference};

    let vertices = [point(0, 0), point(10, 0), point(10, 10), point(0, 10)];
    let square = Region::rectangle([0, 0], [10, 10]).unwrap();
    let cancel = CancellationState::new();
    let expansion = AlgebraicRegion::offset_convex_polygon_with_cancel(&vertices, 0, cancel.token()).unwrap();
    let general = AlgebraicRegion::offset_region_with_cancel(&square, 0, cancel.token()).unwrap();
    let regular = AlgebraicRegion::inset_convex_polygon_with_cancel(&vertices, 0, cancel.token()).unwrap();
    let ConvexInset::Area(ordinary) = AlgebraicRegion::inset_convex_polygon_ordinary_with_cancel(&vertices, 0, cancel.token()).unwrap() else {
        panic!("零半径普通凸内缩应保留整个满维正方形");
    };
    for region in [&expansion, &general, &regular, &ordinary] {
        assert_eq!(region.boundary_piece_count(), 4);
        assert_eq!(region.locate(point(5, 5)).unwrap(), Interior);
        assert_eq!(region.locate(point(0, 5)).unwrap(), Boundary);
        assert_eq!(region.locate(point(12, 5)).unwrap(), Exterior);
        assert!(symmetric_difference(&square, &region.try_to_region().unwrap().unwrap()).unwrap().is_empty());
    }

    let p = P(point(12, 5));
    for region in [&expansion, &general] {
        assert_eq!(region.disk_offset_measurement_radius_nm(), Some(0));
        let measured = nearest_offset_points_with_cancel(OffsetLeft(region, p), cancel.token()).unwrap().unwrap();
        assert_eq!(measured.distance_nm().compare_integer_nm(2).unwrap(), Equal);
        expect_original(measured.left(), [10, 5]);
        expect_original(measured.right(), [12, 5]);
    }
    for region in [&regular, &ordinary] {
        assert_eq!(region.disk_offset_measurement_radius_nm(), None);
        assert_eq!(nearest_offset_points_with_cancel(OffsetLeft(region, p), cancel.token()).err().unwrap().code,
            ErrorCode::ContractMismatch);
    }
}
