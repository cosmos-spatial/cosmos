use cosmos_api::{AlgebraicBoundaryPieceView,AlgebraicRegion,
    ArcDirection::Counterclockwise,DirectedFragment,Point,RawPoint32,Region};

#[path="algebraic_boolean/values.rs"]
mod values;
#[path="general_algebraic_offset/eighth.rs"]
mod eighth;

const L:i32=1_000_000;

fn point([x,y]:[i32;2])->Point {Point::try_from_i32(RawPoint32::new(x,y)).unwrap()}
fn line(start:[i32;2],end:[i32;2])->DirectedFragment {DirectedFragment::Segment {start,end}}

fn circle([x,y]:[i32;2],r:i32,dir:cosmos_api::ArcDirection)->[DirectedFragment;2] {
    let [a,b]=[[x-r,y],[x+r,y]];
    [[a,b],[b,a]].map(|[start,end]|DirectedFragment::Arc {start,end,center:[x,y],direction:dir})
}

fn capsule(a:[i32;2],b:[i32;2],v:[i32;2])->[DirectedFragment;4] {
    let shift=|[x,y]:[i32;2],s|[x+s*v[0],y+s*v[1]];
    let [a0,b0,b1,a1]=[shift(a,-1),shift(b,-1),shift(b,1),shift(a,1)];
    [
        line(a0,b0),DirectedFragment::Arc {start:b0,end:b1,center:b,direction:Counterclockwise},
        line(b1,a1),DirectedFragment::Arc {start:a1,end:a0,center:a,direction:Counterclockwise},
    ]
}

fn exact_equal(a:&Region,b:&Region) {
    assert!(cosmos_api::symmetric_difference(a,b).unwrap().is_empty());
}

#[test]
fn quartic_intersection_is_kept_then_retires_on_union() {
    let a=AlgebraicRegion::offset_convex_polygon(&[[0,0],[10,0],[0,10]].map(point),1).unwrap();
    let b=AlgebraicRegion::offset_convex_polygon(&[[0,0],[8,0],[0,16]].map(point),1).unwrap();
    let x=AlgebraicRegion::intersect((&a,&b)).unwrap();
    let y=AlgebraicRegion::difference((&a,&b)).unwrap();
    drop(b);
    let witness=[[6,-1,1],[4,2,-1]];
    assert_eq!(values::count(&x,witness),2);
    assert_eq!(values::count(&y,witness),2);
    let joined=AlgebraicRegion::unite((&x,&y)).unwrap();
    drop((x,y));
    assert_eq!(values::count(&joined,witness),0);
    assert_eq!(joined.boundary_piece_count(),a.boundary_piece_count());
    assert!(AlgebraicRegion::symmetric_difference((&a,&joined)).unwrap().is_empty());
    assert!(AlgebraicRegion::difference((&a,&a)).unwrap().is_empty());

    let mask=Region::rectangle([-2,-2],[3,4]).unwrap();
    let cut=AlgebraicRegion::intersect((&joined,&mask)).unwrap();
    let reverse=AlgebraicRegion::intersect((&mask,&joined)).unwrap();
    drop((joined,mask,a));
    let mut count=[0,0];
    for i in 0..cut.boundary_piece_count() {
        match cut.boundary_piece_view(i).unwrap() {
            AlgebraicBoundaryPieceView::Segment(_)=>count[0]+=1,
            AlgebraicBoundaryPieceView::Arc(_)=>count[1]+=1,
            _=>panic!("布尔必须返回冻结的完整解析片段"),
        }
    }
    assert_eq!(count,[4,1]);
    let expected=[line([0,-1],[3,-1]),line([3,-1],[3,4]),line([3,4],[-1,4]),line([-1,4],[-1,0]),
        DirectedFragment::Arc {start:[-1,0],end:[0,-1],center:[0,0],direction:Counterclockwise}];
    let expected=Region::from_directed_boundaries(&[&expected]).unwrap();
    exact_equal(&cut.try_to_region().unwrap().unwrap(),&expected);
    exact_equal(&reverse.try_to_region().unwrap().unwrap(),&expected);
}

#[test]
fn frozen_eighth_degree_point_survives_both_orders_and_input_release() {
    let a=capsule([-10*L,10*L],[0,0],[L,L]);
    let b=capsule([4*L,0],[24*L,-10*L],[L,2*L]);
    let source=Region::from_directed_boundaries(&[&a,&b]).unwrap();
    let wide=AlgebraicRegion::offset_region(&source,L as u32).unwrap();
    drop(source);
    let mask=Region::rectangle([L,-3*L],[2*L,0]).unwrap();
    let hit=AlgebraicRegion::intersect((&wide,&mask)).unwrap();
    let rest=AlgebraicRegion::difference((&mask,&wide)).unwrap();
    drop(wide);
    eighth::assert_frozen_point(&hit,L);
    eighth::assert_frozen_point(&rest,L);
    let reunite=AlgebraicRegion::unite((&hit,&rest)).unwrap();
    drop((hit,rest));
    exact_equal(&reunite.try_to_region().unwrap().unwrap(),&mask);
}

#[test]
fn compact_inset_joint_formulas_and_old_quadratic_input_can_feed_the_overlay() {
    let shape=[[-10,-10],[0,0],[5,10],[-10,10]].map(point);
    let inset=AlgebraicRegion::inset_convex_polygon(&shape,1).unwrap();
    let mask=Region::rectangle([-20,-20],[20,20]).unwrap();
    let clipped=AlgebraicRegion::intersect((&mask,&inset)).unwrap();
    assert!(AlgebraicRegion::symmetric_difference((&clipped,&inset)).unwrap().is_empty());
    drop(inset);
    assert_eq!(values::count(&clipped,[[0,1,-1],[0,2,-1]]),2);
    let diamond=[[0,-4],[4,0],[0,4],[-4,0]].map(point);
    let related=AlgebraicRegion::inset_convex_polygon(&diamond,1).unwrap();
    let same=AlgebraicRegion::intersect((&related,&mask)).unwrap();
    assert!(AlgebraicRegion::symmetric_difference((&related,&same)).unwrap().is_empty());

    let a=circle([0,0],5,Counterclockwise);
    let b=circle([4,0],5,Counterclockwise);
    let left=Region::from_directed_boundaries(&[&a]).unwrap();
    let right=Region::from_directed_boundaries(&[&b]).unwrap();
    let lens=cosmos_api::intersect(&left,&right).unwrap();
    let algebraic_mask=AlgebraicRegion::offset_region(&mask,0).unwrap();
    let recovered=AlgebraicRegion::intersect((&lens,&algebraic_mask)).unwrap().try_to_region().unwrap().unwrap();
    exact_equal(&lens,&recovered);
}

#[test]
fn tangency_keeps_two_walks_and_has_no_regular_intersection() {
    let left=circle([-3,0],2,Counterclockwise);
    let right=circle([3,0],2,Counterclockwise);
    let left=Region::from_directed_boundaries(&[&left]).unwrap();
    let right=Region::from_directed_boundaries(&[&right]).unwrap();
    let left=AlgebraicRegion::offset_region(&left,1).unwrap();
    let right=AlgebraicRegion::offset_region(&right,1).unwrap();
    let tangent=AlgebraicRegion::intersect((&left,&right)).unwrap();
    assert!(tangent.is_empty());
    let both=AlgebraicRegion::unite((&left,&right)).unwrap();
    assert_eq!(both.boundary_walk_count(),2);
    assert_eq!(both.boundary_piece_count(),4);
    assert_eq!(both.locate(point([0,0])).unwrap(),cosmos_api::AlgebraicPointLocation::Boundary);
    assert!(AlgebraicRegion::unite((&tangent,&tangent)).unwrap().is_empty());
    assert!(AlgebraicRegion::difference((&tangent,&both)).unwrap().is_empty());
    let identity=AlgebraicRegion::unite((&tangent,&both)).unwrap();
    assert!(AlgebraicRegion::symmetric_difference((&both,&identity)).unwrap().is_empty());
    let cancel=cosmos_api::CancellationState::new();
    cancel.request_cancel();
    let error=AlgebraicRegion::difference_with_cancel((&left,&right),cancel.token()).err().unwrap();
    assert_eq!(error.code,cosmos_api::ErrorCode::Cancelled);
}
