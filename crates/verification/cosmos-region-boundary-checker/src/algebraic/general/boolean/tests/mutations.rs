use super::*;
use crate::algebraic::{
    PublishedConvexInset,publish_convex_inset,
    general::geometry::Carrier,
};
use cosmos_pointset_checker::{Point,RawPoint32};
use core::cmp::Ordering;

#[test]
fn reflected_compact_inset_is_rejected_by_the_actual_preparation_path() {
    let vertex=|[x,y]:[i32;2]|Point::try_from_i32(RawPoint32::new(x,y)).unwrap();
    let polygon=[[-10,-10],[0,0],[5,10],[-10,10]].map(vertex);
    let PublishedConvexInset::Area(inset)=publish_convex_inset(&polygon,1,CANCEL,0).unwrap() else {panic!("需要正面积内缩")};
    let window=rectangle([-20,-20],[20,20]);
    let inputs=[Input::Algebraic(&inset),Input::Legacy(&window)];
    let result=execute(inputs,Intersection,CANCEL,&ledger(inputs,WORKING_SET_LIMIT),||{}).unwrap();
    assert_eq!(result.locate_published(vertex([-8,6]),CANCEL).unwrap(),Some(Ordering::Greater));
    assert_eq!(result.locate_published(vertex([8,-6]),CANCEL).unwrap(),Some(Ordering::Less));
    let ledger=ledger(inputs,WORKING_SET_LIMIT);
    let mut g=Geometry::new(&ledger,CANCEL).unwrap();
    let (mut fragments,split)=source::stage(&mut g,inputs,&ledger).unwrap();
    assert!(prepare_staged(&mut g,&fragments,split,inputs,Intersection,&ledger).unwrap().is_some());
    let mut negate=|values:[_;2]|g.eval.construct_base(&mut g.numbers,values,24,|w,[x,y]| {
        let zero=w.integer(0)?;
        Ok([w.sub(zero,x)?,w.sub(zero,y)?])
    }).unwrap();
    for carrier in &mut fragments.carriers.as_mut_slice()[..split] {
        let Carrier::Line([a,b,c])=*carrier else {panic!("紧凑内缩仅有直线")};
        let [c,_]=negate([c,c]);
        *carrier=Carrier::Line([a,b,c]);
    }
    for fragment in &mut fragments.pieces.as_mut_slice()[..split] {
        fragment.endpoints=fragment.endpoints.map(&mut negate);
    }
    // 旋转 180° 改了全部点和 RHS，载线、方向、共享端点和开面自洽。
    let arrangement=Arrangement::construct(&mut g,&fragments,&ledger).unwrap();
    let deltas=check::embedding_pair(&mut g,&fragments,&arrangement,split,&ledger).unwrap();
    let coverage=Coverage::build_with(&mut g,&fragments,&arrangement,&ledger,selection(Intersection),
        |i|deltas.as_slice()[i]).unwrap();
    assert!(Boundary::extract(&arrangement,&coverage,&ledger,CANCEL).unwrap().edges.len()>0);
    assert_eq!(prepare_staged(&mut g,&fragments,split,inputs,Intersection,&ledger).err().unwrap().code,
        ErrorCode::CandidateRejected);
}

#[test]
fn split_intersection_ids_are_rejected_before_their_false_empty_can_be_signed() {
    let horizontal=rectangle([0,1],[4,3]);
    let vertical=rectangle([1,0],[3,4]);
    let vertical=offset_published_region(&vertical,0,CANCEL).unwrap();
    let inputs=[Input::Legacy(&horizontal),Input::Algebraic(&vertical)];
    let result=execute(inputs,Intersection,CANCEL,&ledger(inputs,WORKING_SET_LIMIT),||{}).unwrap();
    assert_eq!(result.piece_count(),4);
    let ledger=ledger(inputs,WORKING_SET_LIMIT);
    let mut g=Geometry::new(&ledger,CANCEL).unwrap();
    let (fragments,split)=source::stage(&mut g,inputs,&ledger).unwrap();
    source::verify(&mut g,&fragments,split,inputs).unwrap();
    let mut arrangement=Arrangement::construct(&mut g,&fragments,&ledger).unwrap();
    let deltas=check::embedding_pair(&mut g,&fragments,&arrangement,split,&ledger).unwrap();
    let one=g.integer(1).unwrap();
    let three=g.integer(3).unwrap();
    let mut vertices=Buffer::new(&ledger,arrangement.vertices.len()+4).unwrap();
    let mut mapping=Buffer::new(&ledger,arrangement.vertices.len()).unwrap();
    for &[x,y] in arrangement.vertices.as_slice() {
        let cross=[x,y].into_iter().all(|v|[one,three].into_iter().any(|n|g.cmp(v,n).unwrap()==Ordering::Equal));
        let first=vertices.push([x,y],CANCEL).unwrap();
        let second=if cross {vertices.push([x,y],CANCEL).unwrap()}else{first};
        mapping.push([first,second],CANCEL).unwrap();
    }
    assert_eq!(vertices.len(),arrangement.vertices.len()+4);
    for atom in arrangement.atoms.as_mut_slice() {
        let [[_,y],[_,v]]=atom.ends.map(|i|arrangement.vertices.as_slice()[i]);
        let axis=usize::from(g.cmp(y,v).unwrap()!=Ordering::Equal);
        atom.ends=atom.ends.map(|i|mapping.as_slice()[i][axis]);
    }
    arrangement.vertices=vertices;
    let broken=Coverage::build_with(&mut g,&fragments,&arrangement,&ledger,selection(Intersection),
        |i|deltas.as_slice()[i]).unwrap();
    assert_eq!(Boundary::extract(&arrangement,&broken,&ledger,CANCEL).unwrap().edges.len(),0);
    assert_eq!(check::embedding_pair(&mut g,&fragments,&arrangement,split,&ledger).err().unwrap().code,
        ErrorCode::CandidateRejected);
    assert_eq!(check::embedding(&mut g,&fragments,&arrangement,&ledger).unwrap_err().code,ErrorCode::CandidateRejected);
}
