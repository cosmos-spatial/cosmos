use cosmos_api::{
    AlgebraicBoundaryPieceView as View, AlgebraicRegion, ClearanceSupport, ContourClosure::Open,
    DirectedContour, DirectedFragment as Edge, Point, RawPoint32, RegionPointLocation::{Boundary, Exterior, Interior},
    RoundSupport, WireSet, union_round_supports,
};

#[path = "general_erosion/values.rs"]
mod values;

fn disk(diameter_nm: u32) -> AlgebraicRegion {
    let origin = Point::try_from_i32(RawPoint32::new(0, 0)).unwrap();
    union_round_supports(&[RoundSupport { support: ClearanceSupport::Point(origin), diameter_nm }]).unwrap()
}

fn line(start: [i32; 2], end: [i32; 2]) -> Edge { Edge::Segment { start, end } }
fn net(edges: &[Edge]) -> WireSet {
    let contours: Vec<_> = edges.iter().map(|e| DirectedContour {
        fragments: core::slice::from_ref(e), closure: Open,
    }).collect();
    WireSet::from_directed_contours(&contours).unwrap()
}

#[test]
fn a_line_through_a_hole_keeps_all_five_ordered_classes() {
    let r = AlgebraicRegion::difference((&disk(20), &disk(8))).unwrap();
    let w = net(&[line([14, 0], [-14, 0]), line([-14, 0], [14, 0])]);
    let parts = w.partition_by_region(&r).expect("同一规范线边穿过有孔材料应保留五段");
    assert_eq!(parts.edge_range(0), Some(0..5));
    assert_eq!(parts.edge_range(1), None);
    assert_eq!(parts.len(), 5);
    assert!(parts.get(5).is_none());
    let xs = [-14, -10, -4, 4, 10, 14];
    for (i, class) in [Exterior, Interior, Exterior, Interior, Exterior].into_iter().enumerate() {
        let row = parts.get(i).unwrap();
        assert_eq!((row.wire_edge, row.location), (0, class));
        assert!(row.boundary.is_none());
        assert_eq!(row.endpoints, [if i == 0 { Exterior } else { Boundary },
            if i == 4 { Exterior } else { Boundary }]);
        let View::Segment(s) = row.curve else { panic!("应保持直段") };
        for (p, x) in s.endpoints.into_iter().zip([xs[i], xs[i + 1]]) {
            values::integer(p[0], x);
            values::integer(p[1], 0);
        }
    }
}

use cosmos_api::{
    ArcDirection, CancellationState, ErrorCode, Region, RegionRef, WireRegionPartition,
};

fn circle(radius: i32) -> [Edge; 2] {
    let (a, b) = ([-radius, 0], [radius, 0]);
    [[a, b], [b, a]].map(|[start, end]| Edge::Arc {
        start, end, center: [0, 0], direction: ArcDirection::Clockwise,
    })
}

fn covers_edges(partition: &WireRegionPartition<'_>) {
    let mut count = 0;
    for id in 0..partition.wire().edge_count() {
        let range = partition.edge_range(id).unwrap();
        assert!(!range.is_empty());
        assert_eq!(range.start, count);
        for i in range {
            let span = partition.get(i).unwrap();
            assert_eq!(span.wire_edge, id);
            if let Some(b) = span.boundary {
                assert_eq!(span.endpoints, [Boundary; 2]);
                assert_eq!(span.location, Boundary);
                match partition.region() {
                    RegionRef::Ordinary(r) => assert!(r.edge(b.piece).is_some()),
                    RegionRef::Algebraic(r) => assert!(r.boundary_piece_view(b.piece).is_some()),
                }
            } else {
                assert_ne!(span.location, Boundary);
            }
            count += 1;
        }
    }
    assert_eq!(count, partition.len());
    assert!(partition.edge_range(usize::MAX).is_none());
    assert!(partition.get(usize::MAX).is_none());
}

#[test]
fn the_same_circle_is_forward_on_a_shell_and_reverse_on_a_hole() {
    let wall = net(&circle(4));
    let disk4 = disk(8);
    let ring = AlgebraicRegion::difference((&disk(20), &disk4)).unwrap();
    for (r, forward) in [(&disk4, true), (&ring, false)] {
        let map = wall.partition_by_region(r).unwrap();
        covers_edges(&map);
        assert!(!map.is_empty());
        for i in 0..map.len() {
            let span = map.get(i).unwrap();
            assert_eq!(span.boundary.unwrap().same_direction, forward);
            let View::Arc(arc) = span.curve else { panic!("应保持弧") };
            assert!(matches!(arc.direction, ArcDirection::Counterclockwise));
        }
        assert_eq!(map.len(), wall.intersect_algebraic_region(r).unwrap().len());
        assert!(wall.difference_algebraic_region(r).unwrap().is_empty());
    }
}

#[test]
fn tangency_is_two_exterior_open_pieces_with_a_shared_boundary_end() {
    let wire = net(&[line([-9, 5], [9, 5])]);
    let region = disk(10);
    let parts = wire.partition_by_region(&region).unwrap();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts.get(0).unwrap().endpoints, [Exterior, Boundary]);
    assert_eq!(parts.get(1).unwrap().endpoints, [Boundary, Exterior]);
    for i in 0..2 {
        assert_eq!(parts.get(i).unwrap().location, Exterior);
        assert!(parts.get(i).unwrap().boundary.is_none());
    }
    assert!(wire.intersect_algebraic_region(&region).unwrap().is_empty());
    assert_eq!(wire.intersect_algebraic_region_ordinary(&region).unwrap().isolated_points().len(), 1);
}

#[test]
fn ordinary_boundary_and_branch_points_keep_their_own_locations() {
    let r = Region::rectangle([0, 0], [10, 8]).unwrap();
    let w = net(&[line([-2, 0], [12, 0]), line([5, -3], [5, 4]), line([-1, -1], [0, 0])]);
    let parts = w.partition_by_region(&r).unwrap();
    covers_edges(&parts);
    assert!(core::ptr::eq(parts.wire(), &w));
    let mut counts = [0; 3];
    for i in 0..parts.len() {
        let row = parts.get(i).unwrap();
        counts[row.location as usize] += 1;
        if row.location == Interior { assert_eq!(row.endpoints, [Boundary, Interior]); }
        if row.location == Boundary { assert!(row.boundary.unwrap().same_direction); }
    }
    assert_eq!(counts, [1, 2, 4]);
}

#[test]
fn a_major_arc_visits_monotone_pieces_in_published_order() {
    let w = net(&[Edge::Arc {
        start: [5, 0], end: [0, -5], center: [0, 0], direction: ArcDirection::Counterclockwise,
    }]);
    let vertical = Region::rectangle([-3, -10], [3, 10]).unwrap();
    let parts = w.partition_by_region(&vertical).unwrap();
    covers_edges(&parts);
    assert_eq!(parts.wire().edge_count(), 1);
    let expected = [[5, 0], [3, 4], [0, 5], [-3, 4], [-5, 0], [-3, -4], [0, -5]];
    assert_eq!(parts.edge_range(0), Some(0..6));
    for i in 0..6 {
        let span = parts.get(i).unwrap();
        let View::Arc(arc) = span.curve else { panic!("应保持大弧方向") };
        for (which, p) in arc.endpoints.into_iter().enumerate() {
            let [x, y] = expected[i + which];
            values::integer(p[0], x);
            values::integer(p[1], y);
        }
        assert_eq!(span.location, if matches!(i, 1 | 2 | 5) { Interior } else { Exterior });
    }
}

#[test]
fn exact_noninteger_cuts_empty_and_cancelled_are_distinct() {
    use cosmos_api::{AlgebraicDistanceGeometry as G, DistanceGeometry, nearest_algebraic_points};
    let w = net(&[line([-9, 2], [9, 2])]);
    let r = disk(10);
    let parts = w.partition_by_region(&r).unwrap();
    assert_eq!(parts.len(), 3);
    let center = Point::try_from_i32(RawPoint32::new(0, 0)).unwrap();
    let View::Segment(s) = parts.get(1).unwrap().curve else { panic!("应保留解析切点") };
    for end in s.endpoints {
        let pair = nearest_algebraic_points(G::PointView(end), DistanceGeometry::Point(center).into()).unwrap().unwrap();
        assert_eq!(pair.distance_nm().compare_integer_nm(5).unwrap(), core::cmp::Ordering::Equal);
    }
    let empty = AlgebraicRegion::difference((&r, &r)).unwrap();
    let outside = w.partition_by_region(&empty).unwrap();
    assert_eq!(outside.get(0).unwrap().location, Exterior);
    let none = net(&[]);
    assert!(none.partition_by_region(&r).unwrap().is_empty());
    let state = CancellationState::new();
    state.request_cancel();
    let err = none.partition_by_region_with_cancel(&r, state.token()).err().unwrap();
    assert_eq!(err.code, ErrorCode::Cancelled);
}

#[test]
fn an_irrational_radius_gives_two_exact_quartic_cutoffs() {
    let p = |x, y| Point::try_from_i32(RawPoint32::new(x, y)).unwrap();
    let r = union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Circle { center: p(0, 0), through: p(2, 2) },
        diameter_nm: 8,
    }]).unwrap();
    let w = net(&[line([-9, 1], [9, 1])]);
    let parts = w.partition_by_region(&r).unwrap();
    assert_eq!(parts.len(), 3);
    let span = parts.get(1).unwrap();
    assert_eq!(span.location, Interior);
    let View::Segment(s) = span.curve else { panic!("应保持直段") };
    // (4 + 2√2)² - 1 = 23 + 16√2，两个切口分别取负根和正根。
    for (i, [x, y]) in s.endpoints.into_iter().enumerate() {
        values::quartic(x, i == 1);
        values::integer(y, 1);
    }
}
