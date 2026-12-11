use cosmos_api::{
    AlgebraicDistanceGeometry as Geo, AlgebraicMetricScalar, AlgebraicNearestPoints, AlgebraicRegion,
    ArcDirection::{Clockwise, Counterclockwise}, CancellationState, ContourClosure, DirectedContour, DirectedFragment,
    DistanceGeometry, ErrorCode, Point, RawPoint32, Region, WireSet, nearest_algebraic_points,
    nearest_algebraic_points_with_cancel,
};
use core::cmp::Ordering::{Equal, Greater, Less};

#[path = "algebraic_metric/higher_degree.rs"]
mod higher_degree;

fn p([x, y]: [i32; 2]) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn point(x: i32, y: i32) -> Geo<'static> { DistanceGeometry::Point(p([x, y])).into() }

fn measure(a: Geo<'_>, b: Geo<'_>) -> AlgebraicNearestPoints {
    nearest_algebraic_points(a, b).unwrap().unwrap()
}

fn exact(p: [AlgebraicMetricScalar<'_>; 2], [x, y]: [i64; 2]) {
    for (value, integer) in p.into_iter().zip([x, y]) {
        assert_eq!(value.compare_integer(integer).unwrap(), Equal, "坐标应等于 {integer}");
    }
}

fn between(v: AlgebraicMetricScalar<'_>, lo: i64, hi: i64) {
    assert_eq!(v.compare_integer(lo).unwrap(), Greater);
    assert_eq!(v.compare_integer(hi).unwrap(), Less);
}

fn threshold(out: &AlgebraicNearestPoints, n: u64) {
    assert_eq!(out.distance_nm().compare_integer_nm(n).unwrap(), Equal);
    assert_eq!(out.distance_nm().compare_integer_nm(u64::MAX).unwrap(), Less);
}

fn line(start: [i32; 2], end: [i32; 2]) -> DirectedFragment { DirectedFragment::Segment { start, end } }

fn wire<'a>(fragments: &'a [DirectedFragment]) -> DirectedContour<'a> {
    DirectedContour { fragments, closure: ContourClosure::Open }
}

fn polygon<const N: usize>(v: [[i32; 2]; N]) -> [DirectedFragment; N] {
    core::array::from_fn(|i| line(v[i], v[(i + 1) % N]))
}

fn disk([x, y]: [i32; 2], r: i32, direction: cosmos_api::ArcDirection) -> [DirectedFragment; 2] {
    let [a, b] = [[x - r, y], [x + r, y]];
    [[a, b], [b, a]].map(|[start, end]| DirectedFragment::Arc { start, end, center: [x, y], direction })
}

#[test]
fn retained_compact_and_general_insets_keep_the_true_sloped_carrier() {
    let vertices = [[0, 0], [10, 0], [0, 10]];
    let compact = AlgebraicRegion::inset_convex_polygon(&vertices.map(p), 1).unwrap();
    let outline = polygon(vertices);
    let original = Region::from_directed_boundaries(&[&outline]).unwrap();
    let general = AlgebraicRegion::inset_region(&original, 1).unwrap();
    assert!(compact.try_to_region().unwrap().is_none());
    assert!(general.try_to_region().unwrap().is_none());
    let a = measure(Geo::Region(&compact), point(10, 10));
    let b = measure(point(10, 10), Geo::Region(&general));
    drop((compact, general, original));
    for (output, closest) in [(&a, a.left()), (&b, b.right())] {
        // x+y=10−√2，两轴相等；净距 1+5√2，严格介于 8 和 9。
        assert_eq!(output.distance_nm().compare_integer_nm(8).unwrap(), Greater);
        assert_eq!(output.distance_nm().compare_integer_nm(9).unwrap(), Less);
        for coordinate in closest { between(coordinate, 4, 5); }
    }
    exact(a.right(), [10, 10]);
    exact(b.left(), [10, 10]);
}

#[test]
fn mixed_inset_curves_and_points_can_beat_the_area() {
    let area = polygon([[0, 0], [10, 0], [10, 10], [0, 10]]);
    let curve = polygon([[20, 0], [25, 0], [25, 4], [20, 4]]);
    let isolated = polygon([[40, 0], [44, 0], [44, 4], [40, 4]]);
    let original = Region::from_directed_boundaries(&[&area, &curve, &isolated]).unwrap();
    let complete = AlgebraicRegion::inset_region_ordinary(&original, 2).unwrap();
    drop(original);
    assert_eq!((complete.area.boundary_piece_count(), complete.curves.len(), complete.points.len()), (4, 1, 1));
    let near_curve = measure(point(23, 3), Geo::Inset(&complete));
    threshold(&near_curve, 1);
    exact(near_curve.right(), [23, 2]);
    let near_point = measure(Geo::Inset(&complete), point(43, 2));
    threshold(&near_point, 1);
    exact(near_point.left(), [42, 2]);
    let coords = complete.points.point(0).unwrap();
    threshold(&measure(Geo::PointView(coords), Geo::Inset(&complete)), 0);

    let compact = AlgebraicRegion::inset_convex_polygon_ordinary(&[[0, 0], [2, 2], [2, 5], [0, 5]].map(p), 1).unwrap();
    let measured = measure(Geo::ConvexInset(&compact), point(1, 1));
    assert_eq!(measured.left()[0].compare_integer(1).unwrap(), Equal);
    between(measured.left()[1], 2, 3);
    threshold(&measure(Geo::ConvexInset(&compact), point(2, 3)), 1);
    let isolated = AlgebraicRegion::inset_convex_polygon_ordinary(&[[0, 0], [4, 0], [0, 3]].map(p), 1).unwrap();
    let empty = AlgebraicRegion::inset_convex_polygon_ordinary(&[[0, 0], [4, 0], [0, 3]].map(p), 2).unwrap();
    exact(measure(Geo::ConvexInset(&isolated), point(2, 1)).left(), [1, 1]);
    assert!(nearest_algebraic_points(Geo::ConvexInset(&empty), point(1, 1)).unwrap().is_none());
    let cancel = CancellationState::new();
    cancel.request_cancel();
    assert_eq!(nearest_algebraic_points_with_cancel(Geo::ConvexInset(&empty), point(1, 1), cancel.token())
        .err().unwrap().code, ErrorCode::Cancelled);
}

#[test]
fn location_handles_interior_holes_boundaries_and_later_components() {
    let hull = disk([0, 0], 10, Counterclockwise);
    let hole = disk([0, 0], 5, Clockwise);
    let island = disk([0, 0], 1, Counterclockwise);
    let shell = disk([40, 0], 5, Counterclockwise);
    let original = Region::from_directed_boundaries(&[&hull, &hole, &island, &shell]).unwrap();
    let target = AlgebraicRegion::inset_region(&original, 0).unwrap();
    let contained = measure(point(40, 0), Geo::Region(&target));
    threshold(&contained, 0);
    exact(contained.left(), [40, 0]);
    exact(contained.right(), [40, 0]);
    let in_hole = measure(Geo::Region(&target), point(4, 0));
    threshold(&in_hole, 1);
    exact(in_hole.left(), [5, 0]);
    let oblique = measure(Geo::Region(&target), point(3, 4));
    threshold(&oblique, 0);
    exact(oblique.left(), [3, 4]);

    let outside = polygon([[-50, 30], [-48, 30], [-48, 32], [-50, 32]]);
    let inside = polygon([[39, -1], [41, -1], [41, 1], [39, 1]]);
    let both = Region::from_directed_boundaries(&[&outside, &inside]).unwrap();
    for (a, b) in [(Geo::Region(&target), DistanceGeometry::Region(&both).into()),
        (DistanceGeometry::Region(&both).into(), Geo::Region(&target))] {
        threshold(&measure(a, b), 0);
    }
}

#[test]
fn line_arc_buffers_and_ordinary_exact_point_measure_in_both_orders() {
    let arc = [DirectedFragment::Arc { start: [5, 0], end: [-5, 0], center: [0, 0], direction: Counterclockwise }];
    let beam = [line([20, 0], [25, 0])];
    let input = WireSet::from_directed_contours(&[wire(&arc), wire(&beam)]).unwrap();
    let buffer = input.buffer(1).unwrap();
    drop(input);
    threshold(&measure(Geo::Region(&buffer), point(0, 8)), 2);
    exact(measure(point(0, 8), Geo::Region(&buffer)).right(), [0, 6]);
    let q = measure(point(22, 3), Geo::Region(&buffer));
    threshold(&q, 2);
    exact(q.right(), [22, 1]);

    let a = WireSet::from_directed_contours(&[wire(&[line([20, 2], [24, 6])])]).unwrap();
    let b = WireSet::from_directed_contours(&[wire(&[line([20, 5], [24, 2])])]).unwrap();
    let cross = a.intersect_ordinary(&b).unwrap();
    let sample = DistanceGeometry::WirePoint(cross.isolated_points().point(0).unwrap()).into();
    let f = measure(Geo::Region(&buffer), sample);
    assert_eq!(f.distance_nm().compare_integer_nm(2).unwrap(), Greater);
    assert_eq!(f.distance_nm().compare_integer_nm(3).unwrap(), Less);
    assert_eq!(f.left()[1].compare_integer(1).unwrap(), Equal);
    between(f.right()[0], 21, 22);
    between(f.right()[1], 3, 4);
}


#[test]
fn closed_line_tangent_to_true_buffer_arc_and_open_gap_below_one() {
    let track = WireSet::from_directed_contours(&[wire(&[line([0, 0], [4, 0])])]).unwrap();
    let buffer = track.buffer(2).unwrap();
    let tangent = WireSet::from_directed_contours(&[wire(&[line([-3, -2], [-1, 2])])]).unwrap();
    // 竖向直线 x=−2 在实际左半圆上只接触 (−2,0)。
    let exact_tangent = WireSet::from_directed_contours(&[wire(&[line([-2, -1], [-2, 1])])]).unwrap();
    let output = measure(Geo::Region(&buffer), DistanceGeometry::Wire(&exact_tangent).into());
    threshold(&output, 0);
    exact(output.left(), [-2, 0]);
    exact(output.right(), [-2, 0]);
    threshold(&measure(DistanceGeometry::Wire(&tangent).into(), Geo::Region(&buffer)), 0);

    let half = track.buffer_by_diameter(3).unwrap();
    let output = measure(point(-2, 0), Geo::Region(&half));
    assert_eq!(output.distance_nm().compare_integer_nm(0).unwrap(), Greater);
    assert_eq!(output.distance_nm().compare_integer_nm(1).unwrap(), Less);
    between(output.right()[0], -2, -1);
}
