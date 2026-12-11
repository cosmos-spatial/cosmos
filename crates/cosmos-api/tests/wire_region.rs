#![forbid(unsafe_code)]

use cosmos_api::{
    ArcDirection::{Clockwise, Counterclockwise}, CancellationState, ContourClosure::{Closed, Open}, DirectedContour,
    DirectedFragment, ErrorCode, IntegerSign, QuadraticBranch::{Negative, Positive}, Region, WireCarrier, WireIntersectionDimension, WireSet,
};


fn line(start: [i32; 2], end: [i32; 2]) -> DirectedFragment {
    DirectedFragment::Segment { start, end }
}

fn wire(rows: &[&[DirectedFragment]]) -> WireSet {
    let contours: Vec<_> = rows.iter().map(|row| DirectedContour { fragments: row, closure: Open }).collect();
    WireSet::from_directed_contours(&contours).unwrap()
}

fn circle(radius: i32, direction: cosmos_api::ArcDirection) -> [DirectedFragment; 2] {
    let [left, right] = [[-radius, 0], [radius, 0]];
    [[left, right], [right, left]].map(|[start, end]| DirectedFragment::Arc {
        start, end, center: [0, 0], direction,
    })
}

fn integer(point: cosmos_api::WirePoint<'_>) -> [i32; 2] {
    point.0.map(|axis| {
        assert!(axis.radical().is_none());
        let value = axis.center();
        assert_eq!(value.denominator_limbs(), &[1]);
        match (value.sign(), value.numerator_limbs()) {
            (IntegerSign::Zero, []) => 0,
            (IntegerSign::Positive, [n]) => i32::try_from(*n).unwrap(),
            (IntegerSign::Negative, [n]) => -i32::try_from(*n).unwrap(),
            _ => panic!("预期整纳米坐标"),
        }
    })
}

#[test]
fn ring_clip_keeps_the_four_exact_roots_and_closed_cut_ends() {
    let ring = Region::from_directed_boundaries(&[&circle(5, Counterclockwise), &circle(2, Clockwise)]).unwrap();
    let chord = wire(&[&[line([-7, 1], [7, 1])]]);
    let inside = chord.intersect_region(&ring).unwrap();
    let outside = chord.difference_region(&ring).unwrap();
    let boundary = ring.boundary().unwrap();
    drop((ring, chord));

    assert_eq!((inside.edge_count(), outside.edge_count(), boundary.edge_count()), (2, 3, 4));
    assert_eq!(inside.point_count(), 4);
    for (id, (sign, radicand)) in [(Negative, 24), (Negative, 3), (Positive, 3), (Positive, 24)].into_iter().enumerate() {
        let [x, y] = inside.point(id).unwrap().0;
        assert!(matches!(x.center().sign(), IntegerSign::Zero));
        let (branch, value) = x.radical().unwrap();
        assert!(matches!((branch, sign), (Negative, Negative) | (Positive, Positive)));
        assert_eq!(value.numerator_limbs(), &[radicand]);
        assert_eq!(value.denominator_limbs(), &[1]);
        assert!(y.radical().is_none());
        assert_eq!(y.center().numerator_limbs(), &[1]);
        assert_eq!(y.center().denominator_limbs(), &[1]);
    }
    assert_eq!(inside.edge(0).unwrap().endpoints, [0, 1]);
    assert_eq!(inside.edge(1).unwrap().endpoints, [2, 3]);
    assert_eq!(inside.intersect_ordinary(&outside).unwrap().isolated_points().point_count(), 4);
}

#[test]
fn shared_side_cut_endpoints_and_tangent_on_exterior() {
    let frame = Region::rectangle([0, 0], [6, 6]).unwrap();
    let side = [line([-2, 0], [8, 0])];
    let outside_to_corner = [line([-2, 8], [0, 6])];
    let inside_to_corner = [line([4, 4], [6, 6])];
    let source = wire(&[&side, &outside_to_corner, &inside_to_corner]);
    let cut = source.intersect_region_ordinary(&frame).unwrap();
    let endpoints = |w: &WireSet| {
        let mut result = Vec::new();
        for edge in 0..w.edge_count() {
            result.push(w.edge(edge).unwrap().endpoints.map(|id| integer(w.point(id).unwrap())));
        }
        result.sort_unstable();
        result
    };
    assert_eq!(endpoints(cut.curves()), [[[0, 0], [6, 0]], [[4, 4], [6, 6]]]);
    assert_eq!(cut.isolated_points().point_count(), 1);
    assert_eq!(integer(cut.isolated_points().point(0).unwrap()), [0, 6]);
    let difference = source.difference_region(&frame).unwrap();
    assert_eq!(endpoints(&difference), [[[-2, 0], [0, 0]], [[-2, 8], [0, 6]], [[6, 0], [8, 0]]]);
    for id in 0..cut.curves().source_count() {
        let source = cut.curves().source(id).unwrap();
        assert_eq!((source.contour, source.fragment, source.previous, source.next), (id, 0, None, None));
        assert_eq!(source.closure, Open);
    }

    let disk = Region::from_directed_boundaries(&[&circle(5, Counterclockwise)]).unwrap();
    let tangent = wire(&[&[line([-7, 5], [7, 5])]]);
    let hit = tangent.intersect_region_ordinary(&disk).unwrap();
    assert_eq!(hit.dimension(), WireIntersectionDimension::PointsOnly);
    assert_eq!(integer(hit.isolated_points().point(0).unwrap()), [0, 5]);
    assert_eq!(endpoints(&tangent.difference_region(&disk).unwrap()), [[[-7, 5], [7, 5]]]);
}

#[test]
fn disjoint_analytic_arcs_and_rejoined_circle_stay_exact() {
    let [lower, upper] = circle(5, Counterclockwise);
    let source = wire(&[&[lower, upper]]);
    let top = Region::rectangle([-8, 3], [8, 7]).unwrap();
    let bottom = Region::rectangle([-8, -7], [8, -3]).unwrap();
    let slabs = cosmos_api::unite(&top, &bottom).unwrap();
    let caps = source.intersect_region_ordinary(&slabs).unwrap();
    assert_eq!((caps.curves().edge_count(), caps.isolated_points().point_count()), (2, 0));
    let expected = [[[-4, -3], [4, -3]], [[4, 3], [-4, 3]]];
    for (id, endpoints) in expected.into_iter().enumerate() {
        let edge = caps.curves().edge(id).unwrap();
        assert!(matches!(edge.carrier, WireCarrier::Circle { .. }));
        assert_eq!(edge.endpoints.map(|id| integer(caps.curves().point(id).unwrap())), endpoints);
        assert_eq!(edge.subinterval_count(), 1);
    }
    let filled = Region::from_directed_boundaries(&[&[lower, upper]]).unwrap();
    let boundary = filled.boundary().unwrap();
    assert_eq!(boundary.contour_count(), 1);
    assert_eq!(boundary.source(0).unwrap().closure, Closed);
    let full = source.intersect_region(&filled).unwrap();
    let remaining = source.difference_region(&filled).unwrap();
    drop((source, filled, slabs));
    assert!(remaining.is_empty());
    assert_eq!((full.edge_count(), full.point_count()), (2, 2));
    assert_eq!(integer(full.point(0).unwrap()), [-5, 0]);
    assert_eq!(integer(full.point(1).unwrap()), [5, 0]);
    assert!(full.symmetric_difference(&boundary).unwrap().is_empty());
}

#[test]
fn empty_sides_and_pre_cancelled_entry_obey_contract() {
    let empty_region = Region::from_directed_boundaries(&[]).unwrap();
    let area = Region::rectangle([0, 0], [6, 6]).unwrap();
    let empty_wire = wire(&[]);
    let line = wire(&[&[line([-1, 1], [7, 1])]]);
    assert!(empty_region.boundary().unwrap().is_empty());
    assert!(empty_wire.intersect_region_ordinary(&area).unwrap().is_empty());
    assert!(line.intersect_region_ordinary(&empty_region).unwrap().is_empty());
    assert!(empty_wire.difference_region(&empty_region).unwrap().is_empty());
    let reissued = line.difference_region(&empty_region).unwrap();
    assert!(reissued.symmetric_difference(&line).unwrap().is_empty());
    let cancel = CancellationState::new();
    cancel.request_cancel();
    assert_eq!(area.boundary_with_cancel(cancel.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(line.intersect_region_with_cancel(&area, cancel.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(line.difference_region_with_cancel(&area, cancel.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(line.intersect_region_ordinary_with_cancel(&area, cancel.token()).err().unwrap().code, ErrorCode::Cancelled);
}
