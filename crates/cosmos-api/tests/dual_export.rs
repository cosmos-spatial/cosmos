use cosmos_api::*;
use cosmos_api::ArcDirection::{Clockwise, Counterclockwise};
use core::{cell::Cell, cmp::Ordering::Equal};

fn point(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn line(start: [i32; 2], end: [i32; 2]) -> DirectedFragment { DirectedFragment::Segment { start, end } }

fn arc(start: [i32; 2], end: [i32; 2], center: [i32; 2], direction: ArcDirection) -> DirectedFragment {
    DirectedFragment::Arc { start, end, center, direction }
}

fn disk([x, y]: [i32; 2], r: i32, direction: ArcDirection) -> [DirectedFragment; 2] {
    let [a, b] = [[x-r, y], [x+r, y]];
    [arc(a, b, [x, y], direction), arc(b, a, [x, y], direction)]
}

#[test]
fn round_half_even_and_locate_distinct_exact_points() {
    let input = [
        RawPoint32::new(5, -1), RawPoint32::new(7, 1), RawPoint32::new(9, 3),
        RawPoint32::new(11, 5), RawPoint32::new(13, 7), RawPoint32::new(13, 7),
    ];
    let grid = Grid::new([10, 4], 2).unwrap();
    let export = {
        let points = create_point_set_i32(&input).unwrap();
        export_grid(grid, GridGeometry::PointSet(&points)).unwrap()
    };
    assert_eq!(export.point_count(), 5);
    let expected = [[-2, -2], [-2, -2], [0, 0], [0, 0], [2, 2]];
    for (i, position) in expected.into_iter().enumerate() {
        let row = export.point(i).unwrap();
        assert_eq!(row.grid, position);
        assert_eq!(row.source, GridPointSource::Point(i));
        assert_eq!(row.exact_point, i);
        assert_eq!(row.merged, i < 4);
    }
    assert_eq!(export.points_at([-2, -2]).collect::<Vec<_>>(), [0, 1]);
    assert_eq!(export.points_at([0, 0]).collect::<Vec<_>>(), [2, 3]);
    assert_eq!(export.points_at([1, 1]).count(), 0);
    assert_eq!(grid.position_nm([-2, -2]).unwrap(), [6, 0]);
    assert!(export.point(5).is_none());
}

#[test]
fn distinguish_wire_identity_collapsed_edges_and_incompatible_arc() {
    let segments = [line([0, 0], [1, 0]), line([1, 0], [3, 0])];
    let short_arc = [arc([9, 0], [8, 1], [8, 0], Counterclockwise)];
    let long_arc = [arc([25, 0], [23, 4], [20, 0], Counterclockwise)];
    let contours = [&segments[..], &short_arc[..], &long_arc[..]].map(|fragments| DirectedContour {
        fragments, closure: ContourClosure::Open,
    });
    let wire = WireSet::from_directed_contours(&contours).unwrap();
    let coarse = export_grid(Grid::new([0, 0], 4).unwrap(), GridGeometry::WireSet(&wire)).unwrap();
    let fine = export_grid(Grid::new([0, 0], 2).unwrap(), GridGeometry::WireSet(&wire)).unwrap();
    assert_eq!(coarse.edge_count(), wire.edge_count());
    assert_eq!(coarse.wire_source_count(), 4);
    assert_eq!(coarse.wire_source(0).unwrap().next, Some(1));
    assert_eq!(coarse.wire_source(1).unwrap().previous, Some(0));
    let (mut collapsed_arc, mut incompatible_arc, mut true_duplicates) = (false, false, false);
    for i in 0..coarse.edge_count() {
        let base = coarse.edge(i).unwrap();
        for sub in base.wire_subintervals.clone() {
            let record = coarse.wire_subinterval(sub).unwrap();
            assert_eq!(record.edge, i);
            for (end, point) in record.endpoints.into_iter().enumerate() {
                let point = coarse.point(point).unwrap();
                assert_eq!(point.source, GridPointSource::WireSubintervalEndpoint { edge: i, subinterval: record.subinterval, end });
                true_duplicates |= point.exact_point != record.endpoints[end];
            }
            for claim in record.claims {
                let (source, direction) = coarse.wire_claim(claim).unwrap();
                assert!(source < 4);
                assert!(matches!(direction, SourceDirection::Forward));
            }
        }
        if let GridCurve::Arc { full_circle, .. } = base.curve {
            assert!(!full_circle);
            if base.collapsed {
                assert!(base.requires_exact_drawing());
                collapsed_arc = true;
            }
        }
        let edge = fine.edge(i).unwrap();
        if let GridCurve::Arc { center, circle_compatible, .. } = edge.curve
            && center == [10, 0]
        {
            assert!(!edge.collapsed && !circle_compatible && edge.requires_exact_drawing());
            incompatible_arc = true;
        }
    }
    assert!(collapsed_arc && incompatible_arc && true_duplicates);

    let single = [line([0, 0], [1, 0])];
    let wire = WireSet::from_directed_contours(&[DirectedContour {
        fragments: &single, closure: ContourClosure::Open,
    }]).unwrap();
    let rounded = export_grid(Grid::new([0, 0], 2).unwrap(), GridGeometry::WireSet(&wire)).unwrap();
    let edge = rounded.edge(0).unwrap();
    let [a, b] = edge.endpoints.map(|i| rounded.point(i).unwrap());
    assert!(matches!(edge.curve, GridCurve::Segment));
    assert!(edge.collapsed && edge.requires_exact_drawing());
    assert_eq!(a.grid, b.grid);
    assert_ne!(a.exact_point, b.exact_point);
}

#[test]
fn region_preserves_circles_hole_and_original_directed_walks() {
    let shell = disk([0, 0], 10, Counterclockwise);
    let hole = disk([0, 0], 3, Clockwise);
    let island = disk([30, 0], 5, Counterclockwise);
    let region = Region::from_directed_boundaries(&[&shell, &hole, &island]).unwrap();
    let grid = export_grid(Grid::nanometer(), GridGeometry::Region(&region)).unwrap();
    assert!(grid.has_region_components());
    assert_eq!(grid.walk_count(), 3);
    assert_eq!(grid.component_count(), 4);
    let mut hole_hits = 0;
    for i in 0..grid.component_count() {
        let component = grid.component(i).unwrap();
        if component.kind == RegionComponentKind::Hole {
            assert_eq!(component.members.len(), 2);
            for member in component.members {
                let edge = grid.edge(grid.component_member(member).unwrap()).unwrap();
                assert_eq!(edge.region_side.unwrap().right, i);
                assert!(matches!(edge.curve, GridCurve::Arc { direction: Clockwise, radius: 3, .. }));
            }
            hole_hits += 1;
        }
    }
    assert_eq!(hole_hits, 1);
    for walk in 0..grid.walk_count() {
        let row = grid.walk(walk).unwrap();
        assert_eq!(row.edge_count, 2);
        let mut i = row.first_edge;
        for _ in 0..row.edge_count {
            let edge = grid.edge(i).unwrap();
            assert_eq!(edge.walk, Some(walk));
            assert_eq!(edge.region_side.unwrap().left, row.left_component.unwrap());
            assert!(matches!(edge.curve, GridCurve::Arc { circle_compatible: true, full_circle: false, .. }));
            assert!(!edge.requires_exact_drawing());
            i = edge.successor.unwrap();
        }
        assert_eq!(i, row.first_edge);
    }
    let exact = AlgebraicRegion::offset_region(&region, 1).unwrap();
    let rounded = export_grid(Grid::nanometer(), GridGeometry::AlgebraicRegion(&exact)).unwrap();
    assert!(!rounded.has_region_components());
    assert_eq!(rounded.walk_count(), 3);
    assert!((0..rounded.edge_count()).any(|i| matches!(rounded.edge(i).unwrap().curve,
        GridCurve::Arc { direction: Clockwise, radius: 2, circle_compatible: true, .. })));
    for i in 0..rounded.edge_count() {
        let edge = rounded.edge(i).unwrap();
        let next = rounded.edge(edge.successor.unwrap()).unwrap();
        let [end, start] = [edge.endpoints[1], next.endpoints[0]].map(|p| rounded.point(p).unwrap());
        assert_eq!(end.exact_point, start.exact_point);
        assert!(!end.merged && !start.merged);
    }
}

#[test]
fn ordinary_quadratic_and_rational_half_points_round_from_exact_values() {
    let fragments = disk([0, 0], 5, Counterclockwise);
    let disk = Region::from_directed_boundaries(&[&fragments]).unwrap();
    let mask = Region::rectangle([-8, -8], [2, 8]).unwrap();
    let clipped = intersect(&disk, &mask).unwrap();
    let rounded = export_grid(Grid::nanometer(), GridGeometry::Region(&clipped)).unwrap();
    for y in [-5, 5] {
        let index = rounded.points_at([2, y]).next().unwrap();
        assert!(clipped.point(index).unwrap().0[1].radical().is_some());
    }
    let points = create_point_set_i32(&[RawPoint32::new(0, 0)]).unwrap();
    let disk = buffer_points_by_diameter(&points, 3).unwrap();
    let rounded = export_grid(Grid::nanometer(), GridGeometry::Region(&disk)).unwrap();
    assert_eq!(rounded.points_at([-2, 0]).count(), 1);
    assert_eq!(rounded.points_at([2, 0]).count(), 1);
}

#[test]
fn compact_algebraic_and_each_ordinary_result_dimension() {
    let vertices = [point(-10, -10), point(0, 0), point(5, 10), point(-10, 10)];
    let inset = AlgebraicRegion::inset_convex_polygon(&vertices, 1).unwrap();
    assert!(inset.try_to_region().unwrap().is_none());
    let compact = export_grid(Grid::nanometer(), GridGeometry::AlgebraicRegion(&inset)).unwrap();
    // 相邻斜边内移的交点为 (√2−√5, 2√2−√5)。
    assert_eq!(compact.points_at([-1, 1]).count(), 2);

    let left = Region::rectangle([0, 0], [2, 2]).unwrap();
    let right = Region::rectangle([2, 0], [3, 2]).unwrap();
    let hit = intersect_ordinary(&left, &right).unwrap();
    let grid = Grid::nanometer();
    assert!(export_grid(grid, GridGeometry::Region(hit.area())).unwrap().is_empty());
    assert_eq!(export_grid(grid, GridGeometry::ContactCurves(hit.contact_curves())).unwrap().edge_count(), 1);
    assert!(export_grid(grid, GridGeometry::IsolatedPoints(hit.isolated_points())).unwrap().is_empty());
    let right = Region::rectangle([2, 2], [3, 3]).unwrap();
    let hit = intersect_ordinary(&left, &right).unwrap();
    assert_eq!(export_grid(grid, GridGeometry::IsolatedPoints(hit.isolated_points())).unwrap().points_at([2, 2]).count(), 1);

    let strip = Region::rectangle([0, 0], [6, 2]).unwrap();
    let inset = AlgebraicRegion::inset_region_ordinary(&strip, 1).unwrap();
    assert!(export_grid(grid, GridGeometry::AlgebraicRegion(&inset.area)).unwrap().is_empty());
    let curves = export_grid(grid, GridGeometry::ErosionCurves(&inset.curves)).unwrap();
    let edge = curves.edge(0).unwrap();
    assert_eq!(edge.endpoints.map(|p| curves.point(p).unwrap().grid), [[1, 1], [5, 1]]);
    let square = Region::rectangle([0, 0], [2, 2]).unwrap();
    let inset = AlgebraicRegion::inset_region_ordinary(&square, 1).unwrap();
    assert_eq!(export_grid(grid, GridGeometry::ErosionPoints(&inset.points)).unwrap().points_at([1, 1]).count(), 1);
}

#[test]
fn high_degree_endpoint_keeps_exact_identity_and_rounds_correctly() {
    const L: i32 = 1_000_000;
    fn capsule(a: [i32; 2], b: [i32; 2], v: [i32; 2]) -> [DirectedFragment; 4] {
        let shift = |[x, y]: [i32; 2], sign| [x + sign*v[0], y + sign*v[1]];
        let [a0, b0, b1, a1] = [shift(a, -1), shift(b, -1), shift(b, 1), shift(a, 1)];
        [line(a0, b0), arc(b0, b1, b, Counterclockwise), line(b1, a1), arc(a1, a0, a, Counterclockwise)]
    }
    let a = capsule([-10*L, 10*L], [0, 0], [L, L]);
    let b = capsule([4*L, 0], [24*L, -10*L], [L, 2*L]);
    let seed = Region::from_directed_boundaries(&[&a, &b]).unwrap();
    let offset = AlgebraicRegion::offset_region(&seed, L as u32).unwrap();
    let mask = Region::rectangle([L, -3*L], [2*L, 0]).unwrap();
    let rest = AlgebraicRegion::difference((&mask, &offset)).unwrap();
    assert!(rest.try_to_region().unwrap().is_none());
    let grid = export_grid(Grid::nanometer(), GridGeometry::AlgebraicRegion(&rest)).unwrap();
    // Ux/L=(13+2√2−2√5)/8，Uy/L=−√(−5+76√2+52√5+8√10)/8。
    // 分别用 √2∈(1.41421356237309,1.41421356237310)、
    // √5∈(2.23606797749978,2.23606797749980) 和 √10∈(3.16227766016837,3.16227766016839)
    // 作有理区间传递，可得 x∈(1419536.39,1419536.40) 与 y∈(−1952778.42,−1952778.41)。
    let found: Vec<_> = grid.points_at([1_419_536, -1_952_778]).collect();
    assert_eq!(found.len(), 2);
    let [a, b] = [found[0], found[1]].map(|i| grid.point(i).unwrap());
    assert_eq!(a.exact_point, b.exact_point);
    assert!(!a.merged && !b.merged);
    for endpoint in [a, b] {
        let GridPointSource::EdgeEndpoint { edge, end } = endpoint.source else { panic!("端点来源丢失"); };
        let Some(AlgebraicBoundaryPieceView::Arc(arc)) = rest.boundary_piece_view(edge) else { panic!("端点源圆弧丢失"); };
        assert_eq!(arc.endpoints[end][1].source_root_count(), 2);
        assert!(arc.endpoints[end][1].coefficient(AlgebraicScalarPart::Weight, 0).unwrap().sign() < 0);
    }
}

#[test]
fn exact_consumer_runs_on_demand_and_can_return_independent_derivation() {
    let calls = Cell::new(0);
    let points = create_point_set_i32(&[RawPoint32::new(2, 4)]).unwrap();
    let grid = export_grid(Grid::nanometer(), GridGeometry::PointSet(&points)).unwrap();
    assert_eq!(grid.point(0).unwrap().grid, [2, 4]);
    assert_eq!(calls.get(), 0);
    let retained = with_exact_export(
        || { calls.set(calls.get() + 1); Region::rectangle([0, 0], [4, 4]) },
        |exact| {
            assert_eq!(exact.locate(point(1, 1)).unwrap(), RegionPointLocation::Interior);
            difference(exact, &Region::rectangle([1, 1], [3, 3])?)
        },
    ).unwrap();
    assert_eq!(retained.locate(point(2, 2)).unwrap(), RegionPointLocation::Exterior);
    assert_eq!(calls.get(), 1);

    let measured = with_exact_export(
        || nearest_points(DistanceGeometry::Point(point(0, 0)), DistanceGeometry::Point(point(3, 4))),
        |pair| pair.as_ref().unwrap().distance_nm().compare_integer_nm(5),
    ).unwrap();
    assert_eq!(measured, Equal);

    let failed = with_exact_export(
        || -> Result<Region> { Err(Error::new(ErrorCode::ContractMismatch)) },
        |_| { calls.set(calls.get() + 1); Ok(()) },
    );
    assert_eq!(failed.unwrap_err().code, ErrorCode::ContractMismatch);
    assert_eq!(calls.get(), 1);
    let failed = with_exact_export(
        || Region::rectangle([0, 0], [4, 4]),
        |_| -> Result<()> { Err(Error::new(ErrorCode::Cancelled)) },
    );
    assert_eq!(failed.unwrap_err().code, ErrorCode::Cancelled);
}

#[test]
fn failed_or_empty_grid_has_no_partial_output() {
    let empty = PointSet::default();
    assert!(export_grid(Grid::nanometer(), GridGeometry::PointSet(&empty)).unwrap().is_empty());
    assert_eq!(Grid::new([0, 0], 0).unwrap_err().code, ErrorCode::ContractMismatch);
    let out_of_range = Grid::new([i64::MAX, 0], 1).unwrap();
    assert_eq!(out_of_range.position_nm([1, 0]).unwrap_err().code, ErrorCode::CoordinateOutOfRange);
    let source = GridGeometry::Point(point(-2, 0));
    assert_eq!(export_grid(out_of_range, source).err().unwrap().code, ErrorCode::CoordinateOutOfRange);
    let cancelled = CancellationState::new();
    cancelled.request_cancel();
    assert_eq!(export_grid_with_cancel(out_of_range, source, cancelled.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(export_grid(Grid::nanometer(), source).unwrap().point(0).unwrap().grid, [-2, 0]);
}
