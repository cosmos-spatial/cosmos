use core::cmp::Ordering::Equal;
use cosmos_api::{
    AlgebraicDistanceGeometry as Geo, AlgebraicMetricScalar, AlgebraicNearestPoints,
    DistanceGeometry, Point, RawPoint32, Region, nearest_algebraic_points,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }
fn xy(x: i32, y: i32) -> Geo<'static> { DistanceGeometry::Point(p(x, y)).into() }

fn measure(a: Geo<'_>, b: Geo<'_>, n: u64) -> AlgebraicNearestPoints {
    let pair = nearest_algebraic_points(a, b).unwrap().expect("两侧非空");
    assert_eq!(pair.distance_nm().compare_integer_nm(n).unwrap(), Equal);
    assert_eq!(pair.squared_distance().compare_integer((n * n) as i64).unwrap(), Equal);
    pair
}

fn exact(point: [AlgebraicMetricScalar<'_>; 2], expected: [i64; 2]) {
    for (v, n) in point.into_iter().zip(expected) {
        assert_eq!(v.compare_integer(n).unwrap(), Equal);
    }
}

#[test]
fn an_inside_point_has_positive_boundary_distance_and_zero_material_distance() {
    let pair = {
        let r = Region::rectangle([0, 0], [10, 10]).unwrap();
        let point = xy(3, 5);
        measure(DistanceGeometry::Region(&r).into(), point, 0);
        let reverse = measure(Geo::Boundary((&r).into()), point, 3);
        exact(reverse.left(), [0, 5]);
        exact(reverse.right(), [3, 5]);
        measure(point, Geo::Boundary((&r).into()), 3)
    };
    exact(pair.left(), [3, 5]);
    exact(pair.right(), [0, 5]);
}

use cosmos_api::{
    AlgebraicRegion, CancellationState, ClearanceSupport, ContourClosure::Open, DirectedContour,
    DirectedFragment::Segment, ErrorCode, RoundSupport, WireSet, create_point_set_i32, difference,
    nearest_algebraic_points_with_cancel, union_round_supports, unite,
};

fn disk(x: i32, diameter_nm: u32) -> AlgebraicRegion {
    union_round_supports(&[RoundSupport { support: ClearanceSupport::Point(p(x, 0)), diameter_nm }]).unwrap()
}

fn wire(start: [i32; 2], end: [i32; 2]) -> WireSet {
    let path = [Segment { start, end }];
    WireSet::from_directed_contours(&[DirectedContour { fragments: &path, closure: Open }]).unwrap()
}

#[test]
fn outer_hole_and_island_boundaries_agree_with_the_ordinary_point_query() {
    let square = |a, b| Region::rectangle([a, a], [b, b]).unwrap();
    let frame = difference(&square(0, 40), &square(6, 34)).unwrap();
    let r = unite(&frame, &square(15, 25)).unwrap();
    for (x, hit) in [(1i32, 0), (4, 6), (7, 6), (13, 15), (15, 15), (17, 15), (43, 40)] {
        let n = x.abs_diff(hit);
        let pair = measure(xy(x, 20), Geo::Boundary((&r).into()), u64::from(n));
        exact(pair.left(), [i64::from(x), 20]);
        exact(pair.right(), [i64::from(hit), 20]);
        let old = r.nearest_boundary(p(x, 20)).unwrap();
        let nearest = old.get().nearest.unwrap();
        assert_eq!(nearest.points().count(), 1);
        assert_eq!(nearest.arc_count(), 0);
        let q = nearest.points().next().unwrap();
        let old_hit = DistanceGeometry::RegionPoint(q).into();
        measure(old_hit, xy(hit, 20), 0);
        measure(old_hit, xy(x, 20), u64::from(n));
    }
}

#[test]
fn nested_boundaries_are_disjoint_but_the_outer_material_contains_the_inner_wall() {
    let shell = disk(0, 20);
    let inner = disk(2, 6);
    let a = Geo::Boundary((&shell).into());
    let b = Geo::Boundary((&inner).into());
    let pair = measure(a, b, 5);
    exact(pair.left(), [10, 0]);
    exact(pair.right(), [5, 0]);
    let rev = measure(b, a, 5);
    exact(rev.left(), [5, 0]);
    exact(rev.right(), [10, 0]);
    measure(Geo::Region(&shell), b, 0);
    measure(b, Geo::Region(&shell), 0);
    measure(a, Geo::Region(&inner), 5);
    let ring = AlgebraicRegion::difference((&shell, &inner)).unwrap();
    let hit = measure(Geo::Boundary((&ring).into()), xy(6, 0), 1);
    exact(hit.left(), [5, 0]);
    measure(a, Geo::Boundary((&ring).into()), 0);
}

#[test]
fn line_inside_crossing_and_tangent_to_a_disk_have_different_contacts() {
    let shell = disk(0, 20);
    let boundary = Geo::Boundary((&shell).into());
    let line = wire([-1, 0], [6, 0]);
    let support = DistanceGeometry::Wire(&line).into();
    let pair = measure(support, boundary, 4);
    exact(pair.left(), [6, 0]);
    exact(pair.right(), [10, 0]);
    measure(Geo::Region(&shell), support, 0);
    for (y, hit) in [(0, [10, 0]), (10, [0, 10])] {
        let other = wire([-1, y], [13, y]);
        let contact = measure(boundary, DistanceGeometry::Wire(&other).into(), 0);
        exact(contact.left(), hit);
        exact(contact.right(), hit);
    }
}

#[test]
fn ordinary_and_compact_offset_boundaries_keep_the_true_arc_and_inner_point_set() {
    let r = Region::rectangle([0, 0], [12, 10]).unwrap();
    let offset = AlgebraicRegion::offset_convex_polygon(&[p(0, 0), p(12, 0), p(12, 10), p(0, 10)], 5).unwrap();
    let a = Geo::Boundary((&r).into());
    let b = Geo::Boundary((&offset).into());
    measure(a, b, 5);
    measure(a, Geo::Region(&offset), 0);
    let q = measure(xy(-6, -8), b, 5);
    exact(q.right(), [-3, -4]);
    let set = create_point_set_i32(&[RawPoint32::new(5, 5), RawPoint32::new(16, 2)]).unwrap();
    let pair = measure((&set).into(), b, 1);
    exact(pair.left(), [16, 2]);
    exact(pair.right(), [17, 2]);
}

#[test]
fn a_later_disjoint_loop_can_be_the_only_one_contained_without_touching() {
    let a = Region::rectangle([-40, -10], [-30, -2]).unwrap();
    let b = Region::rectangle([2, 2], [8, 8]).unwrap();
    let r = unite(&a, &b).unwrap();
    let boundary = Geo::Boundary((&r).into());
    for raw in [
        Region::rectangle([-42, -12], [-28, 0]).unwrap(),
        Region::rectangle([0, 0], [10, 10]).unwrap(),
    ] {
        measure(boundary, DistanceGeometry::Region(&raw).into(), 0);
        measure(DistanceGeometry::Region(&raw).into(), boundary, 0);
        measure(Geo::Boundary((&raw).into()), boundary, 2);
    }
}

#[test]
fn empty_and_cancelled_boundary_inputs_are_distinct() {
    let ordinary = Region::from_directed_boundaries(&[]).unwrap();
    let algebraic = union_round_supports(&[]).unwrap();
    let cancelled = CancellationState::new();
    cancelled.request_cancel();
    for side in [Geo::Boundary((&ordinary).into()), Geo::Boundary((&algebraic).into())] {
        assert!(nearest_algebraic_points(side, xy(0, 0)).unwrap().is_none());
        assert!(nearest_algebraic_points(xy(0, 0), side).unwrap().is_none());
        let err = nearest_algebraic_points_with_cancel(side, side, cancelled.token()).err().unwrap();
        assert_eq!(err.code, ErrorCode::Cancelled);
    }
}
