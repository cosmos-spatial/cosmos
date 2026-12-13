use cosmos_api::{
    ContourClosure::Open, DirectedContour, DirectedFragment as Edge, Region,
    WireLocationScope::*, WireRunMembership as At, WireSet, region_connectivity,
};

fn line(start: [i32;2], end: [i32;2]) -> Edge { Edge::Segment {start,end} }

fn path(edges: &[Edge]) -> WireSet {
    WireSet::from_directed_contours(&[DirectedContour {fragments:edges,closure:Open}]).unwrap()
}

#[test]
fn both_sides_of_an_isolated_touch_point_refer_to_the_same_zero_length_result() {
    let board=Region::rectangle([0,0],[5,5]).unwrap();
    let wire=path(&[line([-2,2],[2,-2])]);
    let c=region_connectivity(&board).unwrap();
    let partition=c.trace_wire(&wire).unwrap();
    let order=partition.source_order().unwrap();
    let touch=order.runs(0,Material).unwrap();
    assert_eq!(touch.membership(0).expect("孤立点前的经过"),At{start:None,span:None,end:Some(0)});
    assert_eq!(touch.membership(1),Some(At{start:Some(0),span:None,end:None}));
    let length=touch.measure_length(0,64).unwrap();
    let v=length.length().unwrap();
    assert!(v.lower_numerator.is_empty() && v.upper_numerator.is_empty());
    assert_eq!(touch.membership(2),None);
    let outside=order.runs(0,Complement).unwrap();
    assert_eq!(outside.membership(0),Some(At{start:Some(0),span:Some(0),end:None}));
    assert_eq!(outside.membership(1),Some(At{start:None,span:Some(1),end:Some(1)}));
}

use cosmos_api::{
    ArcDirection, CancellationState, CancellationToken, ContourClosure::Closed, ErrorCode, ErrorStage,
    MeasureUnit, WireLength, WireSourceRun as Run, WireSourceRuns, unite,
};

fn n(words:&[u32]) -> u128 {
    assert!(words.len()<=4);
    words.iter().rev().fold(0u128,|a,&b|a<<32|u128::from(b))
}

fn check_length(length:WireLength, expected:u128) {
    let v=length.length().unwrap();
    assert_eq!((v.unit,v.requested_width_bits),(MeasureUnit::Nanometre,24));
    assert!((24..=96).contains(&v.fraction_bits));
    let (lo,hi)=(n(v.lower_numerator),n(v.upper_numerator));
    let value=expected<<v.fraction_bits;
    assert!(lo<=value && value<=hi && hi-lo<=1u128<<(v.fraction_bits-24));
}

fn check_rows(runs:&WireSourceRuns<'_>, row:usize, assignment:[Option<usize>;3]) {
    let m=runs.membership(row).unwrap();
    assert_eq!([m.start,m.span,m.end],assignment);
    for id in assignment.into_iter().flatten() { assert!(runs.get(id).is_some()); }
}

#[test]
fn one_result_on_both_sides_of_the_seam_and_one_ordinary_result() {
    let board=unite(&Region::rectangle([-1,-1],[3,11]).unwrap(),&Region::rectangle([7,-1],[11,11]).unwrap()).unwrap();
    let edges=[line([0,0],[10,0]),line([10,0],[10,10]),line([10,10],[0,10]),line([0,10],[0,0])];
    let wire=WireSet::from_directed_contours(&[
        DirectedContour{fragments:&[line([-4,2],[-4,3])],closure:Open},
        DirectedContour{fragments:&edges,closure:Closed},
    ]).unwrap();
    let c=region_connectivity(&board).unwrap();
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    let runs=order.runs(1,Material).unwrap();
    let (a,b,x)=(Some(0),Some(1),None);
    assert_eq!(runs.membership(0),None);
    assert_eq!(runs.membership(9),None);
    assert_eq!(runs.membership(usize::MAX),None);
    for (k,ids) in [
        [a,a,a],[a,x,b],[b,b,b],[b,b,b],[b,b,b],[b,x,a],[a,a,a],[a,a,a],
    ].into_iter().enumerate() { check_rows(&runs,k+1,ids); }
    for i in 0..2 {
        let (v,cost)=runs.measure_length_with_cost(i,24,CancellationToken::empty()).unwrap();
        assert_eq!(cost.edge_count,3);
        check_length(v,16);
    }
    let outside=order.runs(1,Complement).unwrap();
    check_rows(&outside,2,[None,Some(0),None]);
    check_rows(&outside,6,[None,Some(1),None]);
    check_length(outside.measure_length(1,24).unwrap(),4);
    let full=order.runs(1,All).unwrap();
    check_length(full.measure_length(0,24).unwrap(),40);
    check_rows(&full,8,[Some(0);3]);
}

#[test]
fn losing_just_one_point_does_not_subtract_any_length() {
    let board=Region::rectangle([0,0],[5,5]).unwrap();
    let edges=[line([3,-4],[0,-4]),line([0,-4],[0,0]),line([0,0],[3,-4])];
    let wire=WireSet::from_directed_contours(&[DirectedContour{fragments:&edges,closure:Closed}]).unwrap();
    let c=region_connectivity(&board).unwrap();
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    let outside=order.runs(0,Complement).unwrap();
    assert!(matches!(outside.get(0),Some(Run::Span {second:Some(_),..})));
    check_rows(&outside,0,[Some(0);3]);
    check_rows(&outside,1,[Some(0),Some(0),None]);
    check_rows(&outside,2,[None,Some(0),Some(0)]);
    check_length(outside.measure_length(0,24).unwrap(),12);
    let contacts=order.runs(0,Boundary).unwrap();
    check_rows(&contacts,2,[Some(0),None,None]);
    check_length(contacts.measure_length(0,24).unwrap(),0);
}

#[test]
fn a_wrapped_arc_uses_one_width_limit_and_outlives_the_input() {
    let (v,cost)={
        let board=Region::rectangle([3,-9],[8,9]).unwrap();
        let edges=[
            Edge::Arc {start:[5,0],end:[-5,0],center:[0,0],direction:ArcDirection::Counterclockwise},
            Edge::Arc {start:[-5,0],end:[5,0],center:[0,0],direction:ArcDirection::Counterclockwise},
        ];
        let wire=WireSet::from_directed_contours(&[DirectedContour {fragments:&edges,closure:Closed}]).unwrap();
        let c=region_connectivity(&board).unwrap();
        let trace=c.trace_wire(&wire).unwrap();
        let order=trace.source_order().unwrap();
        let runs=order.runs(0,Material).unwrap();
        let Some(Run::Span {first,second:Some(second),..})=runs.get(0) else {panic!("跨缝共用一次积分")};
        assert_eq!((first.len(),second.len()),(1,1));
        check_rows(&runs,0,[Some(0);3]);
        check_rows(&runs,order.len()-1,[Some(0);3]);
        runs.measure_length_with_cost(0,32,CancellationToken::empty()).unwrap()
    };
    let length=v.length().unwrap();
    assert_eq!(cost.edge_count,2);
    assert_eq!((length.requested_width_bits,length.unit),(32,MeasureUnit::Nanometre));
    let (lo,hi)=(n(length.lower_numerator),n(length.upper_numerator));
    assert!((64..=120).contains(&length.fraction_bits));
    assert!(lo<=hi && hi-lo<=1u128<<(length.fraction_bits-32));
    // 真值为 10 acos(3/5) nm。
    let step=1u128<<(length.fraction_bits-64);
    assert!((lo/step)*10_000_000 >= 92_729_521u128<<64);
    assert!(hi.div_ceil(step)*10_000_000 <= 92_729_522u128<<64);
}

#[test]
fn a_hole_wall_retrace_and_an_open_terminal_point_have_different_membership() {
    let board=cosmos_api::difference(&Region::rectangle([0,0],[10,10]).unwrap(),
        &Region::rectangle([2,2],[8,8]).unwrap()).unwrap();
    let wire=path(&[line([2,2],[8,2]),line([8,2],[2,2]),line([2,2],[5,5]),line([5,5],[8,8])]);
    let c=region_connectivity(&board).unwrap();
    let trace=c.trace_wire(&wire).unwrap();
    let order=trace.source_order().unwrap();
    let runs=order.runs(0,Boundary).unwrap();
    check_rows(&runs,0,[Some(0);3]);
    check_rows(&runs,1,[Some(0);3]);
    check_rows(&runs,2,[Some(0),None,None]);
    check_rows(&runs,3,[None,None,Some(1)]);
    check_length(runs.measure_length(0,24).unwrap(),12);
    check_length(runs.measure_length(1,24).unwrap(),0);
    let hole=order.runs(0,ComplementComponent(1)).unwrap();
    check_rows(&hole,2,[None,Some(0),Some(0)]);
    check_rows(&hole,3,[Some(0),Some(0),None]);
}

#[test]
fn a_missing_result_is_not_a_zero_length_hit() {
    let board=Region::rectangle([0,0],[5,5]).unwrap();
    let wire=path(&[line([-2,0],[-1,1])]);
    let c=region_connectivity(&board).unwrap();
    let table=c.trace_wire(&wire).unwrap();
    let order=table.source_order().unwrap();
    let runs=order.runs(0,Material).unwrap();
    check_rows(&runs,0,[None;3]);
    let err=runs.measure_length(0,0).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::ResultIndexOutOfRange,Some(ErrorStage::InputValidation)));
    let stop=CancellationState::new();
    stop.request_cancel();
    let err=runs.measure_length_with_cancel(usize::MAX,0,stop.token()).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}
