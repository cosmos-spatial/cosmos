use cosmos_api::{
    AlgebraicBoundaryPieceView as View, ContourClosure::Open, DirectedContour,
    DirectedFragment as Edge, Region, RegionPointLocation::{Exterior, Interior},
    SourceDirection::{Forward, Reverse}, WireSet, region_connectivity,
};

#[path = "general_erosion/values.rs"]
mod values;

fn line(a: i32, b: i32, y: i32) -> Edge { Edge::Segment { start: [a, y], end: [b, y] } }
fn net(edges: &[Edge]) -> WireSet {
    let contours: Vec<_> = edges.iter().map(|e| DirectedContour {
        fragments: core::slice::from_ref(e), closure: Open,
    }).collect();
    WireSet::from_directed_contours(&contours).unwrap()
}

#[test]
fn a_reverse_pass_is_reported_only_between_its_actual_endpoints() {
    let wire = net(&[line(0, 12, 0), line(9, 3, 0)]);
    assert_eq!(wire.edge_count(), 1);
    let r = Region::rectangle([1, -1], [6, 1]).unwrap();
    let index = region_connectivity(&r).unwrap();
    let trace = index.trace_wire(&wire).expect("应保留两处来源变更和两处材料切口");
    assert_eq!(trace.edge_range(0), Some(0..5));
    for (s, range) in [0..2, 2..4, 4..5].into_iter().enumerate() {
        assert_eq!(trace.subinterval_range(0, s), Some(range));
    }
    let xs = [0, 1, 3, 6, 9, 12];
    for (i, sub) in [0, 0, 1, 1, 2].into_iter().enumerate() {
        let row = trace.get(i).unwrap();
        assert_eq!((row.part.span.wire_edge, row.subinterval), (0, sub));
        let expected = if i == 1 || i == 2 { Interior } else { Exterior };
        assert_eq!(row.part.span.location, expected);
        let View::Segment(piece) = row.part.span.curve else { panic!("直线必须保持直线") };
        for (p, x) in piece.endpoints.into_iter().zip([xs[i], xs[i + 1]]) {
            values::integer(p[0], x);
        }
        let mut sources: Vec<_> = row.interval.sources().collect();
        sources.sort_unstable_by_key(|s| s.0);
        if sub == 1 {
            assert_eq!(sources, [(0, Forward), (1, Reverse)]);
        } else {
            assert_eq!(sources, [(0, Forward)]);
        }
    }
    assert_eq!(index.partition_wire(&wire).unwrap().len(), 3);
}

use cosmos_api::{
    AlgebraicRegion, ArcDirection, CancellationState, ClearanceSupport, ErrorCode,
    Point, RawPoint32, RegionComponentLocation as Hit, RegionPointLocation::Boundary,
    RoundSupport, union_round_supports,
};

fn disk(diameter_nm: u32) -> AlgebraicRegion {
    let p = Point::try_from_i32(RawPoint32::new(0, 0)).unwrap();
    union_round_supports(&[RoundSupport { support: ClearanceSupport::Point(p), diameter_nm }]).unwrap()
}

#[test]
fn a_reversed_arc_spans_the_top_extremum_and_coincides_with_a_hole_wall() {
    let wire = net(&[
        Edge::Arc { start: [5, 0], end: [-5, 0], center: [0, 0], direction: ArcDirection::Counterclockwise },
        Edge::Arc { start: [-3, 4], end: [3, 4], center: [0, 0], direction: ArcDirection::Clockwise },
    ]);
    let r = AlgebraicRegion::difference((&disk(20), &disk(10))).unwrap();
    let index = region_connectivity(&r).unwrap();
    let trace = index.trace_wire(&wire).unwrap();
    let ends = [[5, 0], [3, 4], [0, 5], [-3, 4], [-5, 0]];
    assert_eq!(trace.len(), 4);
    for i in 0..4 {
        let row = trace.get(i).unwrap();
        let common = row.part.span.boundary.unwrap();
        assert!(!common.same_direction);
        assert_eq!(index.piece(common.piece).unwrap().complement, 1);
        assert_eq!(row.part.location, Hit::Boundary { closed: 0, pieces: &[common.piece as u32] });
        let View::Arc(arc) = row.part.span.curve else { panic!("共边须保持解析圆弧") };
        assert!(matches!(arc.direction, ArcDirection::Counterclockwise));
        for (a, b) in arc.endpoints.into_iter().zip([ends[i], ends[i+1]]) {
            values::integer(a[0], b[0]);
            values::integer(a[1], b[1]);
        }
        let mut ids: Vec<_> = row.interval.sources().collect();
        ids.sort_unstable_by_key(|claim| claim.0);
        if i == 1 || i == 2 { assert_eq!(ids, [(0, Forward), (1, Reverse)]); }
        else { assert_eq!(ids, [(0, Forward)]); }
    }
}

#[test]
fn a_material_cut_equal_to_a_junction_keeps_both_real_contour_neighbors() {
    let path = [line(0, 4, 0), line(4, 10, 0)];
    let wire = WireSet::from_directed_contours(&[DirectedContour { fragments: &path, closure: Open }]).unwrap();
    let r = Region::rectangle([4, 0], [10, 6]).unwrap();
    let index = region_connectivity(&r).unwrap();
    let trace = index.trace_wire(&wire).unwrap();
    assert_eq!(trace.len(), 2);
    let (a, b) = (trace.get(0).unwrap(), trace.get(1).unwrap());
    assert_eq!(a.part.span.location, Exterior);
    assert_eq!(b.part.span.location, Boundary);
    assert!(b.part.span.boundary.unwrap().same_direction);
    assert_eq!(a.part.endpoints[1], b.part.endpoints[0]);
    let Hit::Boundary { pieces, .. } = a.part.endpoints[1] else { panic!("角点") };
    assert_eq!(pieces.len(), 2);
    assert_eq!(a.interval.sources().collect::<Vec<_>>(), [(0, Forward)]);
    assert_eq!(b.interval.sources().collect::<Vec<_>>(), [(1, Forward)]);
    assert_eq!(trace.wire().source(0).unwrap().next, Some(1));
    assert_eq!(trace.wire().source(1).unwrap().previous, Some(0));
    assert!(core::ptr::eq(trace.connectivity(), &index));
}

#[test]
fn every_edge_and_local_interval_restarts_at_its_own_range_with_algebraic_cuts() {
    let wire = net(&[line(-12, 12, 1), line(-4, 4, 1), line(-10, 10, -2)]);
    let r = AlgebraicRegion::difference((&disk(18), &disk(6))).unwrap();
    let index = region_connectivity(&r).unwrap();
    let trace = index.trace_wire(&wire).unwrap();
    assert_eq!(trace.len(), 12);
    let mut next = 0;
    let mut holes = 0;
    for e in 0..2 {
        let range = trace.edge_range(e).unwrap();
        assert_eq!(range.start, next);
        let n = wire.edge(e).unwrap().subinterval_count();
        for k in 0..n {
            let sub = trace.subinterval_range(e, k).unwrap();
            assert_eq!(sub.start, next);
            assert!(!sub.is_empty());
            for i in sub {
                let row = trace.get(i).unwrap();
                assert_eq!((row.part.span.wire_edge, row.subinterval), (e, k));
                let expected = wire.subinterval(e, k).unwrap();
                assert!(row.interval.sources().eq(expected.sources()));
                if let Hit::Complement { complement: 1 } = row.part.location {
                    holes += 1;
                    for v in row.part.endpoints {
                        assert!(matches!(v, Hit::Boundary { .. }));
                    }
                }
                next += 1;
            }
        }
        assert_eq!(range.end, next);
        assert_eq!(trace.subinterval_range(e, n), None);
        assert_eq!(trace.subinterval_range(e, usize::MAX), None);
    }
    assert_eq!((holes, next), (2, trace.len()));
    assert!(trace.get(next).is_none());
    assert_eq!(trace.edge_range(usize::MAX), None);
    assert_eq!(trace.subinterval_range(usize::MAX, 0), None);
}

#[test]
fn operands_of_a_wire_union_are_the_current_sources_and_empty_is_valid() {
    let left = net(&[line(4, 0, 0)]);
    let right = net(&[line(2, 6, 0)]);
    let wire = left.unite(&right).unwrap();
    let empty = union_round_supports(&[]).unwrap();
    let index = region_connectivity(&empty).unwrap();
    let trace = index.trace_wire(&wire).unwrap();
    assert_eq!(trace.len(), 3);
    for i in 0..3 {
        let row = trace.get(i).unwrap();
        assert_eq!(row.part.location, Hit::Complement { complement: 0 });
        assert_eq!(row.subinterval, i);
        assert!(row.interval.sources().eq(wire.subinterval(0, i).unwrap().sources()));
    }
    let blank = net(&[]);
    let zero = index.trace_wire(&blank).unwrap();
    assert!(zero.is_empty() && zero.get(0).is_none() && zero.edge_range(0).is_none());
    let stop = CancellationState::new();
    stop.request_cancel();
    let error = index.trace_wire_with_cancel(&blank, stop.token()).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
}

#[test]
fn opposite_quartic_cutoffs_belong_to_distinct_source_intervals() {
    let p = |x, y| Point::try_from_i32(RawPoint32::new(x, y)).unwrap();
    let r = union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Circle { center: p(0, 0), through: p(2, 2) },
        diameter_nm: 8,
    }]).unwrap();
    let w = net(&[line(-9, 9, 1), line(9, 0, 1)]);
    let index = region_connectivity(&r).unwrap();
    let trace = index.trace_wire(&w).unwrap();
    assert_eq!(trace.len(), 4);
    for i in 0..2 {
        let row = trace.get(i + 1).unwrap();
        assert_eq!(row.subinterval, i);
        assert_eq!(row.part.span.location, Interior);
        assert_eq!(row.interval.sources().len(), i + 1);
        assert_eq!(row.interval.sources().any(|claim| claim == (1, Reverse)), i == 1);
        let View::Segment(s) = row.part.span.curve else { panic!("直段") };
        let [x, y] = s.endpoints[i];
        // 两个界点横坐标互为相反数，平方同为 23 + 16√2。
        values::quartic(x, i == 1);
        values::integer(y, 1);
        values::integer(s.endpoints[1 - i][0], 0);
    }
}
