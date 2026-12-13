use cosmos_api::{
    AlgebraicBoundaryPieceView as View, ContourClosure::Open, DirectedContour,
    DirectedFragment as Edge, Region, RegionComponentLocation as Hit,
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
fn local_reversal_over_a_material_cut_reads_the_opposite_rows_and_endpoints() {
    let wire = net(&[line(0,12,0),line(9,3,0)]);
    let r = Region::rectangle([1,-1],[6,1]).unwrap();
    let c = region_connectivity(&r).unwrap();
    let trace = c.trace_wire(&wire).unwrap();
    let order = trace.source_order().expect("沿原始线走向回读");
    assert_eq!(order.len(),7);
    assert!(!order.is_empty());
    assert_eq!(order.source_range(0),Some(0..5));
    assert_eq!(order.source_range(1),Some(5..7));
    assert_eq!(order.source_range(2),None);
    let xs = [[0,1],[1,3],[3,6],[6,9],[9,12],[9,6],[6,3]];
    for (i,&row) in [0,1,2,3,4,3,2].iter().enumerate() {
        let v = order.get(i).unwrap();
        let original = trace.get(row).unwrap();
        assert_eq!((v.row,v.source),(row,usize::from(i>=5)));
        assert_eq!(v.direction,if i>=5 { Reverse } else { Forward });
        assert_eq!(v.location,original.part.location);
        assert_eq!(v.wire_edge,original.part.span.wire_edge);
        let mut ends = original.part.endpoints;
        if i>=5 { ends.reverse(); }
        assert_eq!(v.endpoints,ends);
        let View::Segment(seg) = v.curve else { panic!("应为线段") };
        for (pt,x) in seg.endpoints.into_iter().zip(xs[i]) { values::integer(pt[0],x); }
    }
    assert!(matches!(order.get(5).unwrap().location,Hit::Complement { complement:0 }));
    assert!(matches!(order.get(6).unwrap().location,Hit::Interior { .. }));
    assert!(order.get(7).is_none() && order.get(usize::MAX).is_none());
    assert_eq!(order.source_range(usize::MAX),None);
}

use cosmos_api::{
    AlgebraicRegion, ArcDirection, CancellationState, ClearanceSupport, ErrorCode, ErrorStage,
    Point, RawPoint32, RoundSupport, union_round_supports, ContourClosure::Closed,
};

fn disk(diameter_nm: u32) -> AlgebraicRegion {
    let p = Point::try_from_i32(RawPoint32::new(0, 0)).unwrap();
    union_round_supports(&[RoundSupport { support: ClearanceSupport::Point(p), diameter_nm }]).unwrap()
}

#[test]
fn opposite_visits_flip_sides_on_the_same_hole_and_keep_the_actual_arc() {
    let wire = net(&[
        Edge::Arc { start:[5,0],end:[-5,0],center:[0,0],direction:ArcDirection::Counterclockwise },
        Edge::Arc { start:[-3,4],end:[3,4],center:[0,0],direction:ArcDirection::Clockwise },
    ]);
    let r = AlgebraicRegion::difference((&disk(20),&disk(10))).unwrap();
    let index = region_connectivity(&r).unwrap();
    let trace = index.trace_wire(&wire).unwrap();
    let order = trace.source_order().unwrap();
    assert!(core::ptr::eq(order.partition(),&trace));
    assert_eq!(order.source_range(0),Some(0..4));
    assert_eq!(order.source_range(1),Some(4..6));
    let expected = [[5,0],[3,4],[0,5],[-3,4],[-5,0],[-3,4],[0,5],[3,4]];
    for i in 0..6 {
        let v = order.get(i).unwrap();
        let b = v.boundary.unwrap();
        assert_eq!(index.piece(b.piece).unwrap().complement,1);
        assert_eq!(b.material_on_left,i>=4);
        let View::Arc(arc) = v.curve else { panic!("共弧") };
        assert_eq!(matches!(arc.direction,ArcDirection::Clockwise),i>=4);
        let pos = i+usize::from(i>=4);
        for (point,q) in arc.endpoints.into_iter().zip(&expected[pos..pos+2]) {
            values::integer(point[0],q[0]);
            values::integer(point[1],q[1]);
        }
    }
}

#[test]
fn necessary_crossings_and_ordinary_source_cuts_reconstruct_the_same_chain() {
    let wire = net(&[
        line(10,0,0),line(3,7,0),Edge::Segment { start:[5,-4],end:[5,4] },line(0,10,0),
    ]);
    let r = Region::rectangle([2,-2],[8,2]).unwrap();
    let c = region_connectivity(&r).unwrap();
    let trace = c.trace_wire(&wire).unwrap();
    let order = trace.source_order().unwrap();
    let mut at = 0;
    let chain:&[&[i32]] = &[&[10,8,7,5,3,2,0],&[3,5,7],&[-4,-2,0,2,4],&[0,2,3,5,7,8,10]];
    for (source,xs) in chain.iter().enumerate() {
        let range = order.source_range(source).unwrap();
        assert_eq!(range,at..at+xs.len()-1);
        at = range.end;
        for (i,part) in range.zip(xs.windows(2)) {
            let v = order.get(i).unwrap();
            assert_eq!(v.source,source);
            let original = trace.get(v.row).unwrap();
            assert!(original.interval.sources().any(|x| x==(source,v.direction)));
            let View::Segment(seg) = v.curve else { panic!("直段") };
            for (pt,&x) in seg.endpoints.into_iter().zip(part) {
                values::integer(pt[usize::from(source==2)],x);
            }
        }
    }
    assert_eq!(at,order.len());
}

#[test]
fn same_coordinate_start_and_end_keep_open_and_closed_neighbors_distinct() {
    let path = [line(0,8,0),line(8,0,0)];
    let wire = WireSet::from_directed_contours(&[
        DirectedContour { fragments:&path,closure:Open },DirectedContour { fragments:&path,closure:Closed },
    ]).unwrap();
    let r = Region::rectangle([0,0],[8,5]).unwrap();
    let c = region_connectivity(&r).unwrap();
    let trace = c.trace_wire(&wire).unwrap();
    let order = trace.source_order().unwrap();
    assert_eq!(order.len(),4);
    for i in 0..4 {
        let v = order.get(i).unwrap();
        assert_eq!(v.source,i);
        assert_eq!(v.row,0);
        assert_eq!(v.boundary.unwrap().material_on_left,i%2==0);
    }
    assert_eq!(wire.source(0).unwrap().previous,None);
    assert_eq!(wire.source(1).unwrap().next,None);
    assert_eq!(wire.source(2).unwrap().previous,Some(3));
    assert_eq!(wire.source(3).unwrap().next,Some(2));
}

#[test]
fn a_tangent_and_a_major_arc_keep_junctions_on_the_original_directed_source() {
    let circle = disk(10);
    let c = region_connectivity(&circle).unwrap();
    let wire = net(&[
        line(12,-12,5),
        Edge::Arc { center:[0,0],start:[-3,4],end:[-3,-4],direction:ArcDirection::Clockwise },
        Edge::Segment { start:[6,0],end:[-6,0] },
    ]);
    let trace = c.trace_wire(&wire).unwrap();
    let order = trace.source_order().unwrap();
    let tangent = order.source_range(0).unwrap();
    assert_eq!(tangent.len(),2);
    let a = order.get(tangent.start).unwrap();
    let b = order.get(tangent.start+1).unwrap();
    assert!(a.boundary.is_none() && b.boundary.is_none());
    assert!(matches!(a.endpoints[1],Hit::Boundary { .. }));
    assert_eq!(a.endpoints[1],b.endpoints[0]);
    let major = order.source_range(1).unwrap();
    let ends = [[-3,4],[0,5],[5,0],[0,-5],[-3,-4]];
    assert_eq!(major.len(),4);
    for (i,w) in major.zip(ends.windows(2)) {
        let v = order.get(i).unwrap();
        assert!(!v.boundary.unwrap().material_on_left);
        let View::Arc(arc) = v.curve else { panic!("圆弧") };
        assert!(matches!(arc.direction,ArcDirection::Clockwise));
        for (pt,xy) in arc.endpoints.into_iter().zip(w) {
            values::integer(pt[0],xy[0]);
            values::integer(pt[1],xy[1]);
        }
    }
}

#[test]
fn the_reverse_side_keeps_an_exact_quartic_cut_and_its_location() {
    let p = |x,y| Point::try_from_i32(RawPoint32::new(x,y)).unwrap();
    let r = union_round_supports(&[RoundSupport {
        support:ClearanceSupport::Circle { center:p(0,0),through:p(2,2) },diameter_nm:8,
    }]).unwrap();
    let w = net(&[line(-9,9,1),line(9,0,1)]);
    let c = region_connectivity(&r).unwrap();
    let trace = c.trace_wire(&w).unwrap();
    let order = trace.source_order().unwrap();
    assert_eq!(order.source_range(1),Some(4..6));
    let first = order.get(4).unwrap();
    let last = order.get(5).unwrap();
    let View::Segment(a) = first.curve else { panic!("直段") };
    let View::Segment(b) = last.curve else { panic!("直段") };
    values::integer(a.endpoints[0][0],9);
    values::quartic(a.endpoints[1][0],true);
    values::quartic(b.endpoints[0][0],true);
    values::integer(b.endpoints[1][0],0);
    assert_eq!(first.endpoints[1],last.endpoints[0]);
    assert!(matches!(last.endpoints[0],Hit::Boundary { .. }));
}

#[test]
fn derived_sources_and_the_empty_path_use_their_own_ids() {
    let wire = net(&[line(4,0,0)]).unite(&net(&[line(2,6,0)])).unwrap();
    let r = union_round_supports(&[]).unwrap();
    let c = region_connectivity(&r).unwrap();
    let trace = c.trace_wire(&wire).unwrap();
    let order = trace.source_order().unwrap();
    for source in 0..wire.source_count() {
        let range = order.source_range(source).unwrap();
        assert!(!range.is_empty());
        for i in range {
            let v = order.get(i).unwrap();
            let raw = trace.get(v.row).unwrap();
            assert_eq!(v.source,source);
            assert!(raw.interval.sources().any(|x| x==(source,v.direction)));
        }
    }
    let blank = net(&[]);
    let empty = c.trace_wire(&blank).unwrap();
    let zero = empty.source_order().unwrap();
    assert!(zero.is_empty() && zero.get(0).is_none() && zero.source_range(0).is_none());
    let stop = CancellationState::new();
    stop.request_cancel();
    let e = empty.source_order_with_cancel(stop.token()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}

#[test]
fn a_major_arc_can_leave_and_reenter_the_same_canonical_edge() {
    let arc = |start,end| Edge::Arc { start,end,center:[0,0],direction:ArcDirection::Counterclockwise };
    let path = [arc([-3,4],[3,4]),arc([3,4],[-3,4])];
    let wire = WireSet::from_directed_contours(&[DirectedContour { fragments:&path,closure:Closed }]).unwrap();
    assert_eq!(wire.edge_count(),2);
    let blank = union_round_supports(&[]).unwrap();
    let c = region_connectivity(&blank).unwrap();
    let trace = c.trace_wire(&wire).unwrap();
    let order = trace.source_order().unwrap();
    let r = order.source_range(0).unwrap();
    let first = order.get(r.start).unwrap();
    let last = order.get(r.end-1).unwrap();
    assert_eq!(first.wire_edge,last.wire_edge);
    assert_ne!(first.subinterval,last.subinterval);
    assert!(r.clone().any(|i| order.get(i).unwrap().wire_edge!=first.wire_edge));
    let View::Arc(a) = first.curve else { panic!("弧") };
    let View::Arc(b) = last.curve else { panic!("弧") };
    values::integer(a.endpoints[0][0],-3);
    values::integer(b.endpoints[1][0],3);
    assert_eq!(wire.source(1).unwrap().next,Some(0));
}
