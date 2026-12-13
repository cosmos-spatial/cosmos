use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    AlgebraicDistanceGeometry as Geo, AlgebraicMetricScalar, AlgebraicNearestPoints, AlgebraicRegion,
    ClearanceSupport, ContourClosure::Open, DirectedContour, DirectedFragment, DistanceGeometry,
    Point, RawPoint32, RoundSupport, WireSet, nearest_algebraic_points, union_round_supports,
};

use cosmos_api::{
    AlgebraicOrdinaryIntersection, ArcDirection, CancellationState, ErrorCode, Region,
    nearest_algebraic_points_with_cancel, unite,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }
fn pt(x: i32, y: i32) -> Geo<'static> { DistanceGeometry::Point(p(x, y)).into() }
fn disk(diameter_nm: u32) -> AlgebraicRegion {
    union_round_supports(&[RoundSupport { support: ClearanceSupport::Point(p(0, 0)), diameter_nm }]).unwrap()
}
fn net(edges: &[DirectedFragment]) -> WireSet {
    let rows: Vec<_> = edges.iter().map(|e| DirectedContour {
        fragments: core::slice::from_ref(e), closure: Open,
    }).collect();
    WireSet::from_directed_contours(&rows).unwrap()
}

fn measure(a: Geo<'_>, b: Geo<'_>, n: u64) -> AlgebraicNearestPoints {
    let pair = nearest_algebraic_points(a, b).unwrap().expect("两侧非空必须返回达值点对");
    assert_eq!(pair.distance_nm().compare_integer_nm(n).unwrap(), Equal);
    pair
}

fn exact(point: [AlgebraicMetricScalar<'_>; 2], expected: [i64; 2]) {
    for (v, n) in point.into_iter().zip(expected) {
        assert_eq!(v.compare_integer(n).unwrap(), Equal);
    }
}

#[test]
fn nearest_isolated_contact_wins_over_a_chord_and_outlives_the_wire() {
    let whole = {
        let edges = [0, 5].map(|y| DirectedFragment::Segment { start: [-9, y], end: [9, y] });
        let hit = net(&edges).intersect_algebraic_region_ordinary(&disk(10)).unwrap();
        let pair = measure(Geo::WireIntersection(&hit), pt(0, 6), 1);
        exact(measure(pt(0, 6), Geo::WireIntersection(&hit), 1).right(), [0, 5]);
        measure(Geo::Curves(hit.curves()), pt(0, 6), 6);
        measure(pt(0, 6), Geo::IsolatedPoints(hit.isolated_points()), 1);
        measure(Geo::Curves(hit.curves()), Geo::IsolatedPoints(hit.isolated_points()), 5);
        measure(Geo::WireIntersection(&hit), Geo::Curves(hit.curves()), 0);
        pair
    };
    exact(whole.left(), [0, 5]);
    exact(whole.right(), [0, 6]);
}

fn mixed() -> AlgebraicOrdinaryIntersection {
    let rect = |a, b| Region::rectangle(a, b).unwrap();
    let left = AlgebraicRegion::offset_region(&rect([0, 0], [30, 4]), 0).unwrap();
    let right = unite(&rect([0, 2], [5, 6]), &rect([10, 4], [16, 8])).unwrap();
    let right = unite(&right, &rect([30, 4], [32, 6])).unwrap();
    AlgebraicRegion::intersect_ordinary((&left, &right)).unwrap()
}

#[test]
fn a_face_a_segment_and_an_isolated_point_can_each_be_nearest() {
    let common = mixed();
    let all = Geo::OrdinaryIntersection(&common);
    for (x, y, d, q) in [(2, 3, 0, [2, 3]), (12, 6, 2, [12, 4]), (33, 8, 5, [30, 4])] {
        exact(measure(all, pt(x, y), d).left(), q);
        exact(measure(pt(x, y), all, d).right(), q);
    }
    let line = Geo::Curves(common.contact_curves());
    let points = Geo::IsolatedPoints(common.isolated_points());
    measure(line, points, 14);
    measure(all, line, 0);
    measure(all, points, 0);
    measure(all, Geo::Region(common.area()), 0);
    measure(all, all, 0);
    let edges = [DirectedFragment::Segment { start: [-9, 5], end: [9, 5] }];
    let tangent = net(&edges).intersect_algebraic_region_ordinary(&disk(10)).unwrap();
    exact(measure(Geo::WireIntersection(&tangent), all, 1).right(), [0, 4]);
    // 整段严格落在目标内部，不与其边界相交。
    let enclosing = Region::rectangle([9, 3], [17, 5]).unwrap();
    measure(line, DistanceGeometry::Region(&enclosing).into(), 0);
}

#[test]
fn a_closed_arc_set_has_no_area_and_uses_an_interior_radial_foot() {
    let ends = [[-5, 0], [5, 0]];
    let arcs = [0, 1].map(|i| DirectedFragment::Arc {
        start: ends[i], end: ends[1 - i], center: [0, 0], direction: ArcDirection::Counterclockwise,
    });
    let circle = net(&arcs).intersect_algebraic_region(&disk(14)).unwrap();
    let source = Geo::Curves(&circle);
    measure(source, pt(0, 0), 5);
    exact(measure(pt(6, 8), source, 5).right(), [3, 4]);
    measure(source, Geo::Region(&disk(4)), 3);
    measure(Geo::Region(&disk(14)), source, 0);
}

#[test]
fn an_irrational_cutoff_can_be_the_nearest_point() {
    let e = [DirectedFragment::Segment { start: [-10, 2], end: [10, 2] }];
    let chord = net(&e).intersect_algebraic_region(&disk(10)).unwrap();
    let pair = nearest_algebraic_points(Geo::Curves(&chord), pt(8, 2)).unwrap().unwrap();
    // 端点为 (√21, 2)。若延伸载线或取整，至少有一个严格比较会失败。
    drop(chord);
    let [x, y] = pair.left();
    assert_eq!(x.compare_integer(4).unwrap(), Greater);
    assert_eq!(x.compare_integer(5).unwrap(), Less);
    assert_eq!(y.compare_integer(2).unwrap(), Equal);
    assert_eq!(pair.distance_nm().compare_integer_nm(3).unwrap(), Greater);
    assert_eq!(pair.distance_nm().compare_integer_nm(4).unwrap(), Less);
    exact(pair.right(), [8, 2]);
}

#[test]
fn empty_tables_are_empty_and_cancellation_precedes_empty() {
    let outside = [DirectedFragment::Segment { start: [8, 9], end: [8, 10] }];
    let hits = net(&outside).intersect_algebraic_region_ordinary(&disk(10)).unwrap();
    let a = disk(2);
    let b = Region::rectangle([3, 4], [6, 7]).unwrap();
    let empty = AlgebraicRegion::intersect_ordinary((&a, &b)).unwrap();
    let state = CancellationState::new();
    state.request_cancel();
    for item in [Geo::WireIntersection(&hits), Geo::OrdinaryIntersection(&empty),
        Geo::Curves(hits.curves()), Geo::IsolatedPoints(hits.isolated_points())] {
        assert!(nearest_algebraic_points(item, pt(0, 0)).unwrap().is_none());
        assert!(nearest_algebraic_points(pt(0, 0), item).unwrap().is_none());
        let error = nearest_algebraic_points_with_cancel(item, pt(0, 0), state.token()).err().unwrap();
        assert_eq!(error.code, ErrorCode::Cancelled);
    }
}

#[test]
fn a_closed_contact_ring_does_not_fill_when_another_component_has_area() {
    let far = Region::rectangle([20, 1], [24, 6]).unwrap();
    let inner = disk(10);
    let annulus = AlgebraicRegion::difference((&disk(14), &inner)).unwrap();
    let a = AlgebraicRegion::unite((&inner, &far)).unwrap();
    let b = AlgebraicRegion::unite((&annulus, &far)).unwrap();
    let common = AlgebraicRegion::intersect_ordinary((&a, &b)).unwrap();
    assert!(!common.area().is_empty() && !common.contact_curves().is_empty());
    let all = Geo::OrdinaryIntersection(&common);
    measure(all, pt(0, 0), 5);
    measure(pt(22, 3), all, 0);
    measure(Geo::Region(&disk(4)), all, 3);
}
