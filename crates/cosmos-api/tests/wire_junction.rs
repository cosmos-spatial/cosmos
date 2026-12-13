use cosmos_api::{
    ContourClosure::Open, DirectedContour, DirectedFragment as Edge, Region, WireSet,
    RegionComponentLocation as Hit, WireSourceTransition::*, region_connectivity,
};

fn segment(start: [i32; 2], end: [i32; 2]) -> Edge { Edge::Segment { start, end } }
fn path(edges: &[Edge]) -> WireSet {
    WireSet::from_directed_contours(&[DirectedContour { fragments: edges, closure: Open }]).unwrap()
}

#[test]
fn entering_at_a_fragment_joint_and_leaving_mid_fragment_preserves_both_rows() {
    let r = Region::rectangle([0,-1],[5,1]).unwrap();
    let c = region_connectivity(&r).unwrap();
    let wire = path(&[segment([-2,0],[0,0]), segment([0,0],[7,0])]);
    let trace = c.trace_wire(&wire).unwrap();
    let order = trace.source_order().unwrap();
    let enter = order.junction_before(1).expect("原片段接头上的穿入");
    assert_eq!(enter.kind, Enter);
    assert_eq!((enter.incoming,enter.outgoing), (Some(0),Some(1)));
    assert_eq!(enter.before, Some(Hit::Complement { complement: 0 }));
    assert!(matches!(enter.at, Hit::Boundary { pieces: [_], .. }));
    assert_eq!(enter.after, Some(Hit::Interior { interior: 0, closed: 0 }));
    assert_eq!(order.junction_after(1).unwrap().kind, Exit);
    assert_eq!(wire.contour_source_range(0), Some(0..2));
    assert_eq!(order.contour_range(0), Some(0..3));
}

use cosmos_api::{ContourClosure::Closed, WireSourceOrder, difference, unite};

fn check_all(order: &WireSourceOrder<'_>) {
    let wire = order.partition().wire();
    let report = cosmos_api::trace_wire_visits(wire, order.partition().connectivity().input()).unwrap();
    assert_eq!(report.contour_count(), wire.contour_count());
    assert_eq!(report.len(), order.len());
    let mut cursor=0;
    let mut sources=0;
    for contour in 0..wire.contour_count() {
        let range=order.contour_range(contour).unwrap();
        let ids=wire.contour_source_range(contour).unwrap();
        assert_eq!((ids.start,range.start),(sources,cursor));
        let (from_report, closure) = report.contour(contour).unwrap();
        assert_eq!(from_report, ids);
        assert_eq!(report.contour_range(contour), Some(range.clone()));
        for id in ids {
            let original=wire.source(id).unwrap();
            assert_eq!(original.contour,contour);
            assert_eq!(original.fragment,id-sources);
            let saved = report.source(id).unwrap();
            assert_eq!((saved.contour, saved.fragment), (original.contour, original.fragment));
            assert_eq!((saved.previous, saved.next), (original.previous, original.next));
            assert_eq!(matches!(closure, Closed), matches!(original.closure, Closed));
            assert_eq!(matches!(saved.closure, Closed), matches!(original.closure, Closed));
            for i in order.source_range(id).unwrap() {
                let part=order.get(i).unwrap();
                assert_eq!((i,part.source),(cursor,id));
                let a=order.junction_before(i).unwrap();
                let b=order.junction_after(i).unwrap();
                assert_eq!(report.junction_before(i), Some(a));
                assert_eq!(report.junction_after(i), Some(b));
                assert_eq!((a.outgoing,b.incoming),(Some(i),Some(i)));
                assert_eq!([a.at,b.at],part.endpoints);
                assert_eq!((a.after,b.before),(Some(part.location),Some(part.location)));
                let closed=matches!(original.closure,Closed);
                let prev=if i>range.start {Some(i-1)} else {closed.then_some(range.end-1)};
                let next=if i+1<range.end {Some(i+1)} else {closed.then_some(range.start)};
                assert_eq!((a.incoming,b.outgoing),(prev,next));
                if let Some(j)=prev {assert_eq!(order.junction_after(j),Some(a));}
                else {assert_eq!((a.kind,a.before),(Start,None));}
                if let Some(j)=next {assert_eq!(order.junction_before(j),Some(b));}
                else {assert_eq!((b.kind,b.after),(End,None));}
                cursor+=1;
            }
        }
        sources+=wire.contour_source_range(contour).unwrap().len();
        assert_eq!(range.end,cursor);
    }
    assert_eq!((sources,cursor),(wire.source_count(),order.len()));
    for bad in [wire.contour_count(),usize::MAX] {
        assert_eq!(wire.contour_source_range(bad),None);
        assert_eq!(order.contour_range(bad),None);
        assert!(report.contour(bad).is_none() && report.contour_range(bad).is_none());
    }
    for bad in [order.len(),usize::MAX] {
        assert_eq!(order.junction_before(bad),None);
        assert_eq!(order.junction_after(bad),None);
        assert!(report.junction_before(bad).is_none() && report.junction_after(bad).is_none());
    }
}

#[test]
fn coincident_ends_and_retraces_join_only_at_a_declared_seam() {
    let edges=[segment([0,0],[3,0]),segment([3,0],[0,0])];
    let wire=WireSet::from_directed_contours(&[
        DirectedContour {fragments:&edges,closure:Open},
        DirectedContour {fragments:&edges,closure:Closed},
    ]).unwrap();
    let board=Region::rectangle([0,-3],[8,3]).unwrap();
    let c=region_connectivity(&board).unwrap();
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    check_all(&order);
    assert_eq!(order.len(),4);
    assert_eq!(order.junction_before(0).unwrap().kind,Start);
    assert_eq!(order.junction_after(1).unwrap().kind,End);
    assert_eq!(order.junction_before(2).unwrap().kind,InteriorContact);
    assert_eq!(order.junction_after(2).unwrap().kind,Continue);
    assert_eq!(order.junction_after(3).unwrap().outgoing,Some(2));
}

#[test]
fn one_shared_vertex_can_switch_open_material_or_continue_outside() {
    let a=Region::rectangle([-10,-10],[0,0]).unwrap();
    let b=Region::rectangle([0,0],[10,10]).unwrap();
    let board=unite(&a,&b).unwrap();
    let holes=difference(&Region::rectangle([-20,-20],[20,20]).unwrap(),&board).unwrap();
    let wire=path(&[segment([-5,-5],[5,5]),segment([5,5],[5,-5]),segment([5,-5],[-5,5])]);
    for (r,through,touch) in [(&board,InteriorChange,ComplementContact),(&holes,ComplementChange,InteriorContact)] {
        let c=region_connectivity(r).unwrap();
        let trace=c.trace_wire(&wire).unwrap();
        let order=trace.source_order().unwrap();
        check_all(&order);
        for (source,expected) in [(0,through),(2,touch)] {
            let range=order.source_range(source).unwrap();
            assert_eq!(range.len(),2);
            let j=order.junction_after(range.start).unwrap();
            assert_eq!(j.kind,expected);
            assert!(matches!(j.at,Hit::Boundary {pieces:[_,_,_,_],..}));
            assert_eq!(j.before==j.after,source==2);
        }
    }
}

#[test]
fn following_the_bottom_edge_backwards_exchanges_the_material_side() {
    let board=Region::rectangle([0,0],[10,10]).unwrap();
    let wire=path(&[segment([-2,0],[7,0]),segment([7,0],[2,0]),segment([2,0],[2,5])]);
    let c=region_connectivity(&board).unwrap();
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    check_all(&order);
    let forward=order.source_range(0).unwrap();
    let reverse=order.source_range(1).unwrap();
    let into=order.junction_after(forward.start).unwrap();
    assert_eq!(into.kind,BeginBoundary);
    assert!(matches!(into.at,Hit::Boundary { pieces:[_,_],.. }));
    let turn=order.junction_before(reverse.start).unwrap();
    assert_eq!(turn.kind,FollowBoundary);
    let a=order.get(turn.incoming.unwrap()).unwrap().boundary.unwrap();
    let b=order.get(turn.outgoing.unwrap()).unwrap().boundary.unwrap();
    assert_eq!(a.piece,b.piece);
    assert!(a.material_on_left && !b.material_on_left);
    let off=order.junction_after(reverse.end-1).unwrap();
    assert_eq!(off.kind,EndBoundary);
    assert!(matches!(off.after,Some(Hit::Interior {..})));
}

#[test]
fn an_arc_around_a_hole_and_an_irrational_cut_keep_their_incident_pieces() {
    use cosmos_api::{AlgebraicRegion, ArcDirection, ClearanceSupport, Point, RawPoint32, RoundSupport, union_round_supports};
    let p=Point::try_from_i32(RawPoint32::new(0,0)).unwrap();
    let disk=|d| union_round_supports(&[RoundSupport {support:ClearanceSupport::Point(p),diameter_nm:d}]).unwrap();
    let r=AlgebraicRegion::difference((&disk(20),&disk(10))).unwrap();
    let wire=path(&[
        segment([0,0],[5,0]),
        Edge::Arc {start:[5,0],end:[-5,0],center:[0,0],direction:ArcDirection::Counterclockwise},
        segment([-5,0],[0,0]),segment([0,0],[11,1]),
    ]);
    let c=region_connectivity(&r).unwrap();
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    check_all(&order);
    let arc=order.source_range(1).unwrap();
    assert!(arc.len()>=2);
    let join=order.junction_before(arc.start).unwrap();
    assert_eq!((join.kind,join.before),(BeginBoundary,Some(Hit::Complement{complement:1})));
    for i in arc.start+1..arc.end {
        assert_eq!(order.junction_before(i).unwrap().kind,FollowBoundary);
    }
    let last=order.junction_after(arc.end-1).unwrap();
    assert_eq!((last.kind,last.after),(EndBoundary,Some(Hit::Complement{complement:1})));
    let r=order.source_range(3).unwrap();
    assert_eq!(r.len(),3);
    assert_eq!(order.junction_after(r.start).unwrap().kind,Enter);
    let off=order.junction_before(r.end-1).unwrap();
    assert_eq!((off.kind,off.after),(Exit,Some(Hit::Complement{complement:0})));
}

#[test]
fn derived_contours_use_local_ids_and_empty_tables_have_no_junction() {
    let board=Region::rectangle([0,0],[5,5]).unwrap();
    let c=region_connectivity(&board).unwrap();
    let a=path(&[segment([4,3],[-2,3])]);
    let b=path(&[segment([2,3],[9,3])]);
    let union=a.unite(&b).unwrap();
    let empty=WireSet::from_directed_contours(&[]).unwrap();
    for wire in [&union,&empty] {
        let trace=c.trace_wire(wire).unwrap();
        let order=trace.source_order().unwrap();
        check_all(&order);
        assert_eq!(order.is_empty(),wire.is_empty());
    }
}
