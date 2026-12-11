use cosmos_api::{
    AlgebraicBoundaryPieceView,AlgebraicRegion,
    ArcDirection::{Clockwise,Counterclockwise},CancellationState,DirectedFragment,ErrorCode,
    ErrorStage,Region,symmetric_difference,
};

#[path="general_erosion/values.rs"]
mod values;

fn ring<const N:usize>(v:[[i32;2];N])->[DirectedFragment;N] {
    core::array::from_fn(|i|DirectedFragment::Segment {start:v[i],end:v[(i+1)%N]})
}

fn circle(center:[i32;2],ends:[[i32;2];2],direction:cosmos_api::ArcDirection)->[DirectedFragment;2] {
    let [a,b]=ends;
    [[a,b],[b,a]].map(|[start,end]|DirectedFragment::Arc {start,end,center,direction})
}

fn disk([x,y]:[i32;2],r:i32,direction:cosmos_api::ArcDirection)->[DirectedFragment;2] {
    circle([x,y],[[x-r,y],[x+r,y]],direction)
}

#[test]
fn ordinary_disk_keeps_the_center_and_cancels_with_input_stage() {
    let outline=disk([3,-2],5,Counterclockwise);
    let source=Region::from_directed_boundaries(&[&outline]).unwrap();
    let exact=AlgebraicRegion::inset_region_ordinary(&source,5).unwrap();
    assert!(AlgebraicRegion::inset_region(&source,5).unwrap().is_empty());
    let gone=AlgebraicRegion::inset_region_ordinary(&source,6).unwrap();
    assert!(gone.area.is_empty() && gone.curves.is_empty() && gone.points.is_empty());
    let state=CancellationState::new();
    state.request_cancel();
    let error=AlgebraicRegion::inset_region_ordinary_with_cancel(&source,5,state.token()).err().unwrap();
    assert_eq!((error.code,error.stage,error.input_index),(ErrorCode::Cancelled,Some(ErrorStage::InputValidation),None));
    drop(source);
    assert!(exact.area.is_empty() && exact.curves.is_empty());
    assert_eq!(exact.points.len(),1);
    let [x,y]=exact.points.point(0).unwrap();
    values::integer(x,3);
    values::integer(y,-2);
}

#[test]
fn circular_ring_collapses_to_an_analytic_circle_with_two_anchors() {
    let shell=disk([0,0],6,Counterclockwise);
    let hole=disk([0,0],2,Clockwise);
    let source=Region::from_directed_boundaries(&[&shell,&hole]).unwrap();
    let ordinary=AlgebraicRegion::inset_region_ordinary(&source,2).unwrap();
    drop(source);
    assert!(ordinary.area.is_empty() && ordinary.points.is_empty());
    assert_eq!(ordinary.curves.len(),2);
    for i in 0..2 {
        let AlgebraicBoundaryPieceView::Arc(arc)=ordinary.curves.piece(i).unwrap() else {panic!("余支撑为解析弧")};
        assert!(matches!(arc.direction,Counterclockwise));
        values::integer(arc.radius,4);
        values::integer(arc.radius_squared,16);
        for [x,y] in [arc.center] {values::integer(x,0);values::integer(y,0);}
        let [a,b]=if i==0 {[-4,4]}else{[4,-4]};
        for ([x,y],x0) in arc.endpoints.into_iter().zip([a,b]) {values::integer(x,x0);values::integer(y,0);}
    }
}

#[test]
fn quartic_contact_endpoints_remain_readable_after_source_drops() {
    let outer=ring([[-20,-4],[20,-4],[20,4],[-20,4]]);
    let hole=circle([0,1],[[2,3],[-2,-1]],Clockwise);
    let source=Region::from_directed_boundaries(&[&outer,&hole]).unwrap();
    let ordinary=AlgebraicRegion::inset_region_ordinary(&source,4).unwrap();
    let regular=AlgebraicRegion::inset_region(&source,4).unwrap();
    drop(source);
    assert!(ordinary.area.is_empty() && ordinary.points.is_empty() && regular.is_empty());
    assert_eq!(ordinary.curves.len(),2);
    for i in 0..2 {
        let AlgebraicBoundaryPieceView::Segment(s)=ordinary.curves.piece(i).unwrap() else {panic!("余支撑为直段")};
        let [[a,y],[b,v]]=s.endpoints;
        values::integer(y,0);
        values::integer(v,0);
        if i==0 {values::integer(a,-16);values::quartic(b,false);}
        else {values::quartic(a,true);values::integer(b,16);}
    }
}

#[test]
fn rectangle_exact_round_trip_and_zero_radius() {
    let source=Region::rectangle([-19,3],[13,14]).unwrap();
    let radius=4;
    let expanded=AlgebraicRegion::offset_region(&source,radius).unwrap().try_to_region().unwrap().unwrap();
    let back=AlgebraicRegion::inset_region_ordinary(&expanded,radius).unwrap();
    drop(expanded);
    assert!(back.curves.is_empty() && back.points.is_empty());
    assert!(symmetric_difference(&source,&back.area.try_to_region().unwrap().unwrap()).unwrap().is_empty());
    let zero=AlgebraicRegion::inset_region_ordinary(&source,0).unwrap();
    assert!(zero.curves.is_empty() && zero.points.is_empty());
    assert!(symmetric_difference(&source,&zero.area.try_to_region().unwrap().unwrap()).unwrap().is_empty());
    let empty=Region::from_directed_boundaries(&[]).unwrap();
    let ordinary=AlgebraicRegion::inset_region_ordinary(&empty,1).unwrap();
    assert!(ordinary.area.is_empty() && ordinary.curves.is_empty() && ordinary.points.is_empty());
}
