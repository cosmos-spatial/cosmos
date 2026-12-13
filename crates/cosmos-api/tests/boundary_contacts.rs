use cosmos_api::{
    Region, RegionIntersectionDimension as AreaDim, RegionPointLocation::Boundary,
    WireIntersectionDimension as D, intersect_region_boundaries, relate_regions,
};

#[path = "general_erosion/values.rs"]
mod values;

#[test]
fn two_overlapping_boxes_have_an_area_intersection_but_their_walls_only_cross_twice() {
    let a = Region::rectangle([0, 0], [8, 6]).unwrap();
    let b = Region::rectangle([3, -2], [10, 4]).unwrap();
    let relation = relate_regions(&a, &b).unwrap();
    assert_eq!(relation.intersection_dimension(), AreaDim::Area);
    assert_eq!(relation.dimension(Boundary, Boundary), AreaDim::Point);
    let reference = a.boundary().unwrap().intersect_ordinary(&b.boundary().unwrap()).unwrap();
    assert_eq!(reference.isolated_points().point_count(), 2);
    for (left, right) in [(&a, &b), (&b, &a)] {
        let contacts = intersect_region_boundaries(left, right).expect("须保留横穿的两个精确点");
        assert_eq!(contacts.dimension(), reference.dimension());
        assert_eq!(contacts.dimension(), D::PointsOnly);
        assert!(contacts.curves().is_empty());
        assert_eq!(contacts.isolated_points().len(), 2);
        for (i, [x, y]) in [[3, 0], [8, 4]].into_iter().enumerate() {
            let point = contacts.isolated_points().point(i).unwrap();
            values::integer(point[0], x);
            values::integer(point[1], y);
        }
    }
}

use cosmos_api::{
    AlgebraicBoundaryPieceView as View, AlgebraicDistanceGeometry as Geo, AlgebraicRegion,
    ArcDirection, CancellationState, ClearanceSupport, ContourClosure::Open, DirectedContour,
    DirectedFragment as Edge, DistanceGeometry, ErrorCode, ErrorStage, Point, RawPoint32,
    RoundSupport, WireSet, difference, intersect_region_boundaries_with_cancel,
    nearest_algebraic_points, union_round_supports, unite,
};
use core::cmp::Ordering::Equal;

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }
fn disk(x: i32, d: u32) -> AlgebraicRegion {
    union_round_supports(&[RoundSupport { support: ClearanceSupport::Point(p(x, 0)), diameter_nm: d }]).unwrap()
}
fn net(edges: &[Edge]) -> WireSet {
    let contours: Vec<_> = edges.iter().map(|e| DirectedContour {
        fragments: core::slice::from_ref(e), closure: Open,
    }).collect();
    WireSet::from_directed_contours(&contours).unwrap()
}
fn line(x: i32, u: i32, y: i32) -> Edge { Edge::Segment { start: [x, y], end: [u, y] } }

#[test]
fn a_shared_segment_does_not_hide_a_crossing_or_duplicate_its_own_ends() {
    let a = Region::rectangle([0, 0], [30, 4]).unwrap();
    let crossing = Region::rectangle([1, 2], [5, 6]).unwrap();
    let seam = Region::rectangle([10, 4], [16, 8]).unwrap();
    let tip = Region::rectangle([30, 4], [32, 6]).unwrap();
    let b = unite(&unite(&crossing, &seam).unwrap(), &tip).unwrap();
    let lifted = AlgebraicRegion::offset_region(&a, 0).unwrap();
    let contacts = intersect_region_boundaries(&b, &lifted).unwrap();
    assert_eq!(contacts.dimension(), D::Curve);
    assert_eq!(contacts.curves().len(), 1);
    assert_eq!(contacts.isolated_points().len(), 3);
    let (curves, points) = contacts.into_parts();
    drop((a, b, lifted));
    let View::Segment(s) = curves.piece(0).unwrap() else { panic!("共线段") };
    for (point, x) in s.endpoints.into_iter().zip([10, 16]) {
        values::integer(point[0], x);
        values::integer(point[1], 4);
    }
    for (i, x) in [1, 5, 30].into_iter().enumerate() {
        let [u, v] = points.point(i).unwrap();
        values::integer(u, x);
        values::integer(v, 4);
    }
    let gap = nearest_algebraic_points((&curves).into(), (&points).into()).unwrap().unwrap();
    assert_eq!(gap.distance_nm().compare_integer_nm(5).unwrap(), Equal);
}

#[test]
fn the_same_curve_survives_both_aligned_and_opposite_winding() {
    let inner = disk(0, 10);
    let ring = AlgebraicRegion::difference((&disk(0, 20), &inner)).unwrap();
    for other in [&inner, &ring] {
        let contacts = intersect_region_boundaries(&inner, other).unwrap();
        assert!(contacts.isolated_points().is_empty());
        assert_eq!(contacts.dimension(), D::Curve);
        let arcs = contacts.curves();
        assert_eq!(arcs.len(), 4);
        for i in 0..arcs.len() {
            let View::Arc(arc) = arcs.piece(i).unwrap() else { panic!("保留共圆弧") };
            assert!(matches!(arc.direction, ArcDirection::Counterclockwise));
        }
        let center = DistanceGeometry::Point(p(0, 0)).into();
        let out = nearest_algebraic_points((&contacts).into(), center).unwrap().unwrap();
        assert_eq!(out.distance_nm().compare_integer_nm(5).unwrap(), Equal);
    }
}

#[test]
fn internal_tangency_and_strict_containment_differ_even_when_both_areas_overlap() {
    let a = disk(0, 20);
    let b = disk(6, 8);
    let c = disk(4, 8);
    let touch = intersect_region_boundaries(&a, &b).unwrap();
    assert_eq!(touch.dimension(), D::PointsOnly);
    assert_eq!(touch.isolated_points().len(), 1);
    let [x, y] = touch.isolated_points().point(0).unwrap();
    values::integer(x, 10);
    values::integer(y, 0);
    assert!(intersect_region_boundaries(&a, &c).unwrap().is_empty());
    let gap = nearest_algebraic_points(Geo::Boundary((&a).into()), Geo::Boundary((&c).into()))
        .unwrap().unwrap();
    assert_eq!(gap.distance_nm().compare_integer_nm(2).unwrap(), Equal);
    let inside = net(&[line(-4, 4, 0)]);
    assert!(inside.intersect_region_boundary(&a).unwrap().is_empty());
    assert!(!inside.intersect_algebraic_region_ordinary(&a).unwrap().is_empty());
}

#[test]
fn a_wire_crossing_an_island_has_six_points_and_no_inside_segments() {
    let square = |a, b| Region::rectangle([a, a], [b, b]).unwrap();
    let frame = difference(&square(0, 40), &square(4, 36)).unwrap();
    let board = unite(&frame, &square(10, 16)).unwrap();
    let wire = net(&[line(44, -4, 12), line(6, 20, 12)]);
    let result = wire.intersect_region_boundary(&board).unwrap();
    let reference = wire.intersect_ordinary(&board.boundary().unwrap()).unwrap();
    assert_eq!(result.dimension(), D::PointsOnly);
    assert_eq!(result.isolated_points().len(), reference.isolated_points().point_count());
    assert_eq!(result.isolated_points().len(), 6);
    for (i, x) in [0, 4, 10, 16, 36, 40].into_iter().enumerate() {
        let [u, v] = result.isolated_points().point(i).unwrap();
        values::integer(u, x);
        values::integer(v, 12);
    }
}

#[test]
fn wire_overlap_crossing_endpoint_and_a_separate_contact_are_not_double_counted() {
    let r = Region::rectangle([0, 0], [8, 6]).unwrap();
    let w = net(&[
        line(10, -1, 0), Edge::Segment { start: [4, -1], end: [4, 8] },
        Edge::Segment { start: [8, 0], end: [7, 4] },
    ]);
    let parts = w.intersect_region_boundary(&r).unwrap();
    assert_eq!(parts.dimension(), D::Curve);
    assert_eq!(parts.curves().len(), 2);
    assert_eq!(parts.isolated_points().len(), 1);
    let [x, y] = parts.isolated_points().point(0).unwrap();
    values::integer(x, 4);
    values::integer(y, 6);
    let q = DistanceGeometry::Point(p(4, 2)).into();
    let gap = nearest_algebraic_points((&parts).into(), q).unwrap().unwrap();
    assert_eq!(gap.distance_nm().compare_integer_nm(2).unwrap(), Equal);
}

#[test]
fn quartic_crossings_of_a_wire_and_a_window_match_after_inputs_drop() {
    let (a, b) = {
        let disk = union_round_supports(&[RoundSupport {
            support: ClearanceSupport::Circle { center: p(0, 0), through: p(2, 2) }, diameter_nm: 8,
        }]).unwrap();
        let wire = net(&[line(-9, 9, 1)]);
        let mask = Region::rectangle([-9, 1], [9, 9]).unwrap();
        (wire.intersect_region_boundary(&disk).unwrap(), intersect_region_boundaries(&disk, &mask).unwrap())
    };
    for result in [a, b] {
        assert_eq!(result.dimension(), D::PointsOnly);
        assert_eq!(result.isolated_points().len(), 2);
        for i in 0..2 {
            let [x, y] = result.isolated_points().point(i).unwrap();
            values::quartic(x, i == 1);
            values::integer(y, 1);
        }
    }
}

#[test]
fn empty_boundaries_and_early_cancellation() {
    let r = Region::from_directed_boundaries(&[]).unwrap();
    let w = net(&[]);
    let circle = disk(0, 10);
    assert!(intersect_region_boundaries(&circle, &r).unwrap().is_empty());
    assert!(w.intersect_region_boundary(&circle).unwrap().is_empty());
    let stop = CancellationState::new();
    stop.request_cancel();
    for result in [
        intersect_region_boundaries_with_cancel(&r, &circle, stop.token()),
        w.intersect_region_boundary_with_cancel(&circle, stop.token()),
    ] {
        let e = result.err().unwrap();
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    }
}
