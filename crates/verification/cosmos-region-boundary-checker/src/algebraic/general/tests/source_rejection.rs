use super::*;
use generate::{Block,BlockKind,Fragment,Fragments};
use geometry::{Carrier,Geometry,SourceEdge};
use cosmos_intersection::ArcDirection::Counterclockwise;
use crate::algebraic::general::buffer::Buffer;
use core::cmp::Ordering;

#[test]
fn wrong_source_circle_radius_is_rejected_before_arrangement() {
    let arcs=[[[-5,0],[5,0]],[[5,0],[-5,0]]].map(|[start,end]|DirectedFragment::Arc {
        start,end,center:[0,0],direction:Counterclockwise,
    });
    let disk=crate::publish_integer_contours(&[&arcs],None,CANCEL,0).unwrap();
    let book=ledger(&disk,WORKING_SET_LIMIT);
    let mut g=Geometry::new(&book,CANCEL).unwrap();
    let mut fragments=Fragments::generate(&disk,0,&mut g,&book).unwrap();
    let one=g.integer(1).unwrap();
    for carrier in fragments.carriers.as_mut_slice() {
        let Carrier::Circle {radius,..}=carrier else {panic!("源圆");};
        *radius=one;
    }
    let error=check::blocks(&mut g,&disk,0,&fragments,&book).unwrap_err();
    assert_eq!(error.code,ErrorCode::CandidateRejected);
}

#[test]
fn zero_line_normal_is_rejected_before_arrangement() {
    let box_region=rectangle();
    let book=ledger(&box_region,WORKING_SET_LIMIT);
    let mut g=Geometry::new(&book,CANCEL).unwrap();
    let mut fragments=Fragments::generate(&box_region,0,&mut g,&book).unwrap();
    let zero=g.integer(0).unwrap();
    fragments.carriers.as_mut_slice()[0]=Carrier::Line([zero;3]);
    let error=check::blocks(&mut g,&box_region,0,&fragments,&book).unwrap_err();
    assert_eq!(error.code,ErrorCode::CandidateRejected);
}

#[test]
fn source_chain_with_same_quadrant_long_arc_cannot_skip_its_four_extrema() {
    let a=[3,4];
    let b=[4,3];
    let vertices=[b,[10,3],[10,12],[-10,12],[-10,10],[5,10],a];
    let mut outline=[DirectedFragment::Arc {start:a,end:b,center:[0,0],direction:Counterclockwise};7];
    for (slot,ends) in outline[1..].iter_mut().zip(vertices.windows(2)) {
        *slot=DirectedFragment::Segment {start:ends[0],end:ends[1]};
    }
    let source=crate::publish_integer_contours(&[&outline],None,CANCEL,0).unwrap();
    let ledger=ledger(&source,WORKING_SET_LIMIT);
    let mut g=Geometry::new(&ledger,CANCEL).unwrap();
    // 真来源、整条有向长弧、闭合顺序均保持，只绕过原片的极值切分。
    let mut malformed=Fragments {
        carriers:Buffer::new(&ledger,source.edge_count()).unwrap(),
        pieces:Buffer::new(&ledger,source.edge_count()).unwrap(),
        blocks:Buffer::new(&ledger,source.edge_count()).unwrap(),
        single_chain:false,
    };
    let expected=[a,b].map(|[x,y]|[g.integer(x.into()).unwrap(),g.integer(y.into()).unwrap()]);
    let mut found=0;
    for i in 0..source.edge_count() {
        let edge=SourceEdge::read(&source,i,&mut g.numbers,&mut g.eval).unwrap();
        if edge.arc.is_some() {
            assert_eq!(g.cmp_point(edge.endpoints[0],expected[0]).unwrap(),Ordering::Equal);
            assert_eq!(g.cmp_point(edge.endpoints[1],expected[1]).unwrap(),Ordering::Equal);
            found+=1;
        }
        let carrier=malformed.carriers.push(edge.carrier,CANCEL).unwrap();
        malformed.pieces.push(Fragment {carrier,endpoints:edge.endpoints,arc:edge.arc,source:i},CANCEL).unwrap();
        malformed.blocks.push(Block {source:i,range:[i,i+1],kind:BlockKind::Original},CANCEL).unwrap();
    }
    assert_eq!(found,1);
    let error=check::blocks(&mut g,&source,0,&malformed,&ledger).unwrap_err();
    assert_eq!(error.code,ErrorCode::CandidateRejected);
}
