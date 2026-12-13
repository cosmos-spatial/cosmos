use cosmos_api::{
    ContourClosure::Open, DirectedContour, DirectedFragment as Edge, Region, WireSet,
    WireLocationScope::*, WireSourceRun::*, WireSourceTransition::ComplementContact, region_connectivity,
};

fn line(start: [i32;2], end: [i32;2]) -> Edge { Edge::Segment {start,end} }

fn path(edges: &[Edge]) -> WireSet {
    WireSet::from_directed_contours(&[DirectedContour {fragments:edges,closure:Open}]).unwrap()
}

#[test]
fn isolated_contact_is_present_in_closed_material_and_breaks_the_complement() {
    let board=Region::rectangle([0,0],[5,5]).unwrap();
    let wire=path(&[line([-2,2],[2,-2])]);
    let c=region_connectivity(&board).unwrap();
    let partition=c.trace_wire(&wire).unwrap();
    let order=partition.source_order().unwrap();
    let runs=order.runs(0,Material).expect("孤立接触不能丢失");
    assert_eq!(runs.len(),1);
    let at=order.junction_before(1).unwrap();
    assert_eq!(at.kind,ComplementContact);
    assert_eq!(runs.get(0),Some(Point{at}));
    let outer=order.runs(0,Complement).unwrap();
    assert_eq!(outer.len(),2);
    assert_eq!(outer.get(0),Some(Span {first:0..1,second:None,start_included:true,end_included:false}));
    assert_eq!(outer.get(1),Some(Span {first:1..2,second:None,start_included:false,end_included:true}));
    assert!(order.runs(0,Interior).unwrap().is_empty());
}

use cosmos_api::{
    ArcDirection, CancellationState, ContourClosure::Closed, ErrorCode, ErrorStage,
    WireSourceRun, difference, unite,
};
use core::ops::Range;

fn span(first:Range<usize>,second:Option<Range<usize>>,a:bool,b:bool) -> WireSourceRun<'static> {
    Span { first,second,start_included:a,end_included:b }
}

fn ring(edges:&[Edge]) -> WireSet {
    WireSet::from_directed_contours(&[DirectedContour {fragments:edges,closure:Closed}]).unwrap()
}

#[test]
fn wrapped_component_precedes_a_second_one_and_keeps_the_global_visit_numbers() {
    let left=Region::rectangle([-1,-1],[3,11]).unwrap();
    let right=Region::rectangle([7,-1],[11,11]).unwrap();
    let board=unite(&left,&right).unwrap();
    let edges=[line([0,0],[10,0]),line([10,0],[10,10]),line([10,10],[0,10]),line([0,10],[0,0])];
    let wire=WireSet::from_directed_contours(&[
        DirectedContour{fragments:&[line([-4,2],[-4,3])],closure:Open},
        DirectedContour{fragments:&edges,closure:Closed},
    ]).unwrap();
    let c=region_connectivity(&board).unwrap();
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    assert_eq!(order.contour_range(1),Some(1..9));
    let runs=order.runs(1,Material).unwrap();
    assert_eq!(runs.len(),2);
    assert_eq!(runs.get(0),Some(span(7..9,Some(1..2),true,true)));
    assert_eq!(runs.get(1),Some(span(3..6,None,true,true)));
    let inner=order.runs(1,Interior).unwrap();
    assert_eq!(inner.get(0),Some(span(7..9,Some(1..2),false,false)));
    assert_eq!(inner.get(1),Some(span(3..6,None,false,false)));
    assert_eq!(order.runs(1,All).unwrap().get(0),Some(Cycle{rows:1..9}));
    assert!(runs.get(2).is_none() && runs.get(usize::MAX).is_none());
    assert!(core::ptr::eq(runs.order(),&order));
}

#[test]
fn coincident_open_ends_remain_two_contacts_while_a_closed_path_loses_one_point() {
    let board=Region::rectangle([0,0],[5,5]).unwrap();
    let edges=[line([0,0],[3,-2]),line([3,-2],[2,-3]),line([2,-3],[0,0])];
    for closure in [Open,Closed] {
        let wire=WireSet::from_directed_contours(&[DirectedContour { fragments:&edges,closure }]).unwrap();
        let c=region_connectivity(&board).unwrap();
        let trace=c.trace_wire(&wire).unwrap();
        let order=trace.source_order().unwrap();
        let points=order.runs(0,Material).unwrap();
        assert_eq!(points.get(0),Some(Point{at:order.junction_before(0).unwrap()}));
        if matches!(closure,Open) {
            assert_eq!(points.len(),2);
            assert_eq!(points.get(1),Some(Point{at:order.junction_after(2).unwrap()}));
        } else { assert_eq!(points.len(),1); }
        let outside=order.runs(0,ComplementComponent(0)).unwrap();
        assert_eq!(outside.len(),1);
        assert_eq!(outside.get(0),Some(span(0..3,None,false,false)));
    }
    let wire=ring(&[edges[1],edges[2],edges[0]]);
    let c=region_connectivity(&board).unwrap();
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    assert_eq!(order.runs(0,Complement).unwrap().get(0),Some(span(2..3,Some(0..2),false,false)));
}

#[test]
fn an_interval_ending_at_the_seam_needs_no_empty_second_range() {
    let edges=[line([0,0],[2,-2]),line([2,-2],[2,2]),line([2,2],[0,0])];
    let wire=ring(&edges);
    let board=Region::rectangle([-1,0],[5,5]).unwrap();
    let c=region_connectivity(&board).unwrap();
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    let runs=order.runs(0,ClosedComponent(0)).unwrap();
    assert_eq!(runs.len(),1);
    assert_eq!(runs.get(0),Some(span(2..4,None,true,true)));
    let open=order.runs(0,InteriorComponent(0)).unwrap();
    assert_eq!(open.get(0),Some(span(2..4,None,false,false)));
    assert_eq!(order.runs(0,Boundary).unwrap().len(),2);
}

#[test]
fn following_a_circular_hole_and_retracing_a_segment_preserves_each_visit() {
    use cosmos_api::{AlgebraicRegion, ClearanceSupport, Point, RawPoint32, RoundSupport, union_round_supports};
    let p=Point::try_from_i32(RawPoint32::new(0,0)).unwrap();
    let disk=|d| union_round_supports(&[RoundSupport {support:ClearanceSupport::Point(p),diameter_nm:d}]).unwrap();
    let r=AlgebraicRegion::difference((&disk(20),&disk(10))).unwrap();
    let wire=path(&[
        line([0,0],[5,0]), Edge::Arc {start:[5,0],end:[-5,0],center:[0,0],direction:ArcDirection::Counterclockwise},
        line([-5,0],[0,0]),line([0,0],[-5,0]),
    ]);
    let c=region_connectivity(&r).unwrap();
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    let arc=order.source_range(1).unwrap();
    let boundary=order.runs(0,Boundary).unwrap();
    assert_eq!(boundary.len(),2);
    assert_eq!(boundary.get(0),Some(span(arc.clone(),None,true,true)));
    assert_eq!(boundary.get(1),Some(WireSourceRun::Point{at:order.junction_after(order.len()-1).unwrap()}));
    let hole=order.runs(0,ComplementComponent(1)).unwrap();
    assert_eq!(hole.len(),2);
    assert_eq!(hole.get(0),Some(span(0..arc.start,None,true,false)));
    assert_eq!(hole.get(1),Some(span(arc.end..order.len(),None,false,false)));
    assert!(order.runs(0,Interior).unwrap().is_empty());
}

#[test]
fn open_components_are_separated_at_a_vertex_but_closed_copper_is_continuous() {
    let a=Region::rectangle([-4,-4],[0,0]).unwrap();
    let b=Region::rectangle([0,0],[4,4]).unwrap();
    let board=unite(&a,&b).unwrap();
    let wire=path(&[line([-3,-3],[3,3]),line([3,3],[3,-3]),line([3,-3],[-3,3])]);
    let c=region_connectivity(&board).unwrap();
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    let metal=order.runs(0,Material).unwrap();
    let inner=order.runs(0,Interior).unwrap();
    assert_eq!(metal.len(),2);
    assert_eq!(metal.get(0),Some(span(0..3,None,true,true)));
    assert_eq!(metal.get(1),Some(Point { at:order.junction_before(5).unwrap() }));
    assert_eq!(inner.len(),2);
    assert_eq!(inner.get(0),Some(span(0..1,None,true,false)));
    assert_eq!(inner.get(1),Some(span(1..3,None,false,false)));
    let voids=difference(&Region::rectangle([-10,-10],[10,10]).unwrap(),&board).unwrap();
    let index=region_connectivity(&voids).unwrap();
    let table=index.trace_wire(&wire).unwrap();
    let seq=table.source_order().unwrap();
    assert_eq!(seq.runs(0,Complement).unwrap().len(),2);
}

#[test]
fn invalid_numbers_are_not_empty_selections_and_pre_cancel_wins() {
    let r=Region::rectangle([1,1],[3,3]).unwrap();
    let c=region_connectivity(&r).unwrap();
    let w=path(&[line([-4,0],[6,0])]);
    let trace=c.trace_wire(&w).unwrap();
    let order=trace.source_order().unwrap();
    let empty=order.runs(0,Material).unwrap();
    assert!(empty.is_empty() && empty.get(0).is_none());
    for (id,scope) in [(1,Material),(0,ClosedComponent(1)),(0,InteriorComponent(1)),(0,ComplementComponent(1))] {
        let err=order.runs(id,scope).err().unwrap();
        assert_eq!((err.code,err.stage),(ErrorCode::ResultIndexOutOfRange,Some(ErrorStage::InputValidation)));
    }
    let stop=CancellationState::new();
    stop.request_cancel();
    let err=order.runs_with_cancel(usize::MAX,All,stop.token()).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}
