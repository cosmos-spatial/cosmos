use cosmos_api::{
    AlgebraicBoundaryPieceView as View, AlgebraicRegion, ArcDirection, CancellationState,
    ClearanceSupport, ContourClosure::Open, DirectedContour, DirectedFragment as Edge,
    ErrorCode, ErrorStage, Point, RawPoint32, Region, RegionComponentLocation as Hit,
    RoundSupport, SourceDirection::Reverse, WireSet, region_connectivity, trace_wire_visits,
    trace_wire_visits_with_cancel, union_round_supports,
};

#[path = "general_erosion/values.rs"]
mod values;

fn net(edges: &[Edge]) -> WireSet {
    let contours: Vec<_> = edges.iter().map(|edge| DirectedContour {
        fragments: core::slice::from_ref(edge), closure: Open,
    }).collect();
    WireSet::from_directed_contours(&contours).unwrap()
}

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }
fn line(x: i32, u: i32) -> Edge { Edge::Segment { start: [x, 1], end: [u, 1] } }

#[test]
fn repeated_passes_keep_the_same_quartic_cut_after_inputs_are_gone() {
    let report = {
        let r = union_round_supports(&[RoundSupport {
            support: ClearanceSupport::Circle { center: p(0,0), through: p(2,2) }, diameter_nm: 8,
        }]).unwrap();
        let w = net(&[line(-9,9), line(9,0)]);
        let c = region_connectivity(&r).unwrap();
        let trace = c.trace_wire(&w).unwrap();
        let order = trace.source_order().unwrap();
        let report = trace_wire_visits(&w, &r).unwrap();
        assert_eq!(report.row_count(), trace.len());
        assert_eq!(report.wire_edge_count(), w.edge_count());
        assert_eq!((report.len(), report.source_count()), (6, 2));
        assert_eq!(report.source_range(1), Some(4..6));
        for i in 0..report.len() {
            let a = report.get(i).unwrap();
            let b = order.get(i).unwrap();
            assert_eq!((a.source, a.row, a.direction), (b.source, b.row, b.direction));
            assert_eq!((a.wire_edge, a.subinterval), (b.wire_edge, b.subinterval));
            assert_eq!((a.location, a.endpoints, a.boundary), (b.location, b.endpoints, b.boundary));
        }
        report
    };
    let head = report.get(4).unwrap();
    let tail = report.get(5).unwrap();
    assert_eq!(head.direction, Reverse);
    let View::Segment(a) = head.curve else { panic!() };
    let View::Segment(b) = tail.curve else { panic!() };
    values::integer(a.endpoints[0][0], 9);
    values::quartic(a.endpoints[1][0], true);
    values::quartic(b.endpoints[0][0], true);
    values::integer(b.endpoints[1][0], 0);
    assert_eq!(head.endpoints[1], tail.endpoints[0]);
    assert!(matches!(head.endpoints[1], Hit::Boundary { .. }));
    assert!(report.get(6).is_none() && report.source_range(usize::MAX).is_none());
}

#[test]
fn opposite_hole_visits_keep_material_side_arc_and_components() {
    let disk = |diameter_nm| union_round_supports(&[RoundSupport {
        support: ClearanceSupport::Point(p(0,0)), diameter_nm,
    }]).unwrap();
    let wire = net(&[
        Edge::Arc { start: [5,0], end: [-5,0], center: [0,0], direction: ArcDirection::Counterclockwise },
        Edge::Arc { start: [-3,4], end: [3,4], center: [0,0], direction: ArcDirection::Clockwise },
    ]);
    let r = AlgebraicRegion::difference((&disk(20), &disk(10))).unwrap();
    let report = trace_wire_visits(&wire, &r).unwrap();
    drop((wire, r));
    assert_eq!((report.interior_count(), report.closed_count(), report.hole_count()), (1,1,1));
    assert_eq!(report.source_range(0), Some(0..4));
    assert_eq!(report.source_range(1), Some(4..6));
    for i in 0..6 {
        let visit = report.get(i).unwrap();
        let b = visit.boundary.unwrap();
        assert_eq!(report.piece(b.piece).unwrap().complement, 1);
        assert_eq!(b.material_on_left, i >= 4);
        let View::Arc(arc) = visit.curve else { panic!() };
        assert_eq!(matches!(arc.direction, ArcDirection::Clockwise), i >= 4);
    }
    assert!(report.piece(report.piece_count()).is_none());
}

#[test]
fn empty_wire_and_empty_target_preserve_the_other_side() {
    let blank = net(&[]);
    let area = Region::rectangle([0,0], [8,8]).unwrap();
    let report = trace_wire_visits(&blank, &area).unwrap();
    assert!(report.is_empty() && report.get(0).is_none() && report.source_range(0).is_none());
    assert_eq!((report.piece_count(), report.closed_count()), (4,1));
    let empty = union_round_supports(&[]).unwrap();
    let w = net(&[line(8,0); 16]);
    let report = trace_wire_visits(&w, &empty).unwrap();
    assert_eq!((report.len(), report.row_count(), report.piece_count()), (16,1,0));
    for i in 0..16 {
        assert_eq!(report.source_range(i), Some(i..i+1));
        let v = report.get(i).unwrap();
        assert_eq!((v.source, v.row), (i, 0));
        assert!(matches!(v.location, Hit::Complement { complement: 0 }));
    }
    let stop = CancellationState::new();
    stop.request_cancel();
    let err = trace_wire_visits_with_cancel(&blank, &empty, stop.token()).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}
