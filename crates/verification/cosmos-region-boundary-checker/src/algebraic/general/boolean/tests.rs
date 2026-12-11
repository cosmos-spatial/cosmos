use super::*;
use crate::algebraic::general::offset_published_region;
use crate::{DirectedFragment,PublishedRegion,publish_integer_contours};
use cosmos_foundation::ErrorCode;
use cosmos_intersection::ArcDirection::Counterclockwise;
use cosmos_pointset_checker::{Point,RawPoint32};
use cosmos_runtime::LedgerState;
use core::cmp::Ordering;
use MaterialBooleanOperation::{Difference,Intersection,Union};

extern crate std;

mod mutations;

const CANCEL:CancellationToken<'static>=CancellationToken::empty();

fn rectangle([x0,y0]:[i32;2],[x1,y1]:[i32;2])->PublishedRegion {
    let points=[[x0,y0],[x1,y0],[x1,y1],[x0,y1]];
    let sides=core::array::from_fn::<_,4,_>(|i|DirectedFragment::Segment {
        start:points[i],end:points[(i+1)%4],
    });
    publish_integer_contours(&[&sides],None,CANCEL,0).unwrap()
}

fn vertex([x,y]:[i32;2])->Point {Point::try_from_i32(RawPoint32::new(x,y)).unwrap()}

fn ledger(inputs:[Input<'_>;2],limit:u64)->ResourceLedger {
    let borrowed=Input::borrowed(inputs).unwrap()+size_of::<CancellationState>() as u64;
    ResourceLedger::new(borrowed,fixed_control(0).unwrap(),limit,limit).unwrap()
}

#[test]
fn rejects_misbinding_operands_transposed_roles_and_wrong_requested_operation() {
    let legacy=rectangle([0,0],[8,8]);
    let source=rectangle([3,2],[11,6]);
    let wide=offset_published_region(&source,1,CANCEL).unwrap();
    let inputs=[Input::Legacy(&legacy),Input::Algebraic(&wide)];
    let ledger=ledger(inputs,WORKING_SET_LIMIT);
    let mut g=Geometry::new(&ledger,CANCEL).unwrap();
    let (fragments,split)=source::stage(&mut g,inputs,&ledger).unwrap();
    source::verify(&mut g,&fragments,split,inputs).unwrap();
    assert_eq!(source::verify(&mut g,&fragments,split+1,inputs).unwrap_err().code,ErrorCode::CandidateRejected);
    assert_eq!(source::verify(&mut g,&fragments,split,[inputs[1],inputs[0]]).unwrap_err().code,ErrorCode::CandidateRejected);
    let arrangement=Arrangement::construct(&mut g,&fragments,&ledger).unwrap();
    let deltas=check::embedding_pair(&mut g,&fragments,&arrangement,split,&ledger).unwrap();
    let correct=|i|deltas.as_slice()[i];
    let swapped=|i| {let [left,right]=correct(i);[right,left]};
    let truth=selection(Difference);
    let expected=|inside|holds(Difference,inside);
    let coverage=Coverage::build_with(&mut g,&fragments,&arrangement,&ledger,truth,correct).unwrap();
    coverage.verify_with(&mut g,&arrangement,&fragments,&ledger,expected,[1,1],correct).unwrap();
    // 换位仍满足全部标量净出现，同步求解得到的双侧标签对错误角色自洽。
    let wrong=Coverage::build_with(&mut g,&fragments,&arrangement,&ledger,truth,swapped).unwrap();
    wrong.verify_with(&mut g,&arrangement,&fragments,&ledger,expected,[1,1],swapped).unwrap();
    assert_eq!(wrong.verify_with(&mut g,&arrangement,&fragments,&ledger,expected,[1,1],correct).unwrap_err().code,
        ErrorCode::CandidateRejected);
    // 相同几何和角色都合法，但换用交集表后得到另一组真实跳变边。
    let intersect=Coverage::build_with(&mut g,&fragments,&arrangement,&ledger,selection(Intersection),correct).unwrap();
    intersect.verify_with(&mut g,&arrangement,&fragments,&ledger,|inside|holds(Intersection,inside),
        [1,1],correct).unwrap();
    assert!((0..arrangement.atoms.len()*2).any(|i|coverage.selects(i)!=intersect.selects(i)));
    assert_eq!(intersect.verify_with(&mut g,&arrangement,&fragments,&ledger,expected,[1,1],correct).unwrap_err().code,
        ErrorCode::CandidateRejected);
}

#[test]
fn algebraic_boolean_budget_and_final_cancel_release_pending_result() {
    let legacy=rectangle([0,0],[8,8]);
    let source=rectangle([3,2],[11,6]);
    let wide=offset_published_region(&source,1,CANCEL).unwrap();
    let inputs=[Input::Algebraic(&wide),Input::Legacy(&legacy)];
    let measured=ledger(inputs,WORKING_SET_LIMIT);
    let result=execute(inputs,Intersection,CANCEL,&measured,||{}).unwrap();
    let snapshot=measured.snapshot();
    assert!(result.piece_count()>0 && snapshot.used>snapshot.exit && snapshot.pending==0);
    assert!(snapshot.high_water>snapshot.borrowed+snapshot.used);
    assert_eq!(Input::borrowed([inputs[0],inputs[0]]).unwrap(),wide.borrowed_bytes().unwrap());
    let tight=ledger(inputs,snapshot.high_water-1);
    assert_eq!(execute(inputs,Intersection,CANCEL,&tight,||{}).err().unwrap().code,ErrorCode::BudgetExceeded);
    let cancel=CancellationState::new();
    let final_ledger=ledger(inputs,snapshot.high_water);
    assert_eq!(execute(inputs,Intersection,cancel.token(),&final_ledger,||cancel.request_cancel()).err().unwrap().code,
        ErrorCode::Cancelled);
    for entry in [tight.snapshot(),final_ledger.snapshot()] {
        assert_eq!((entry.state,entry.used,entry.pending),(LedgerState::Sealed,entry.exit,0));
    }
    std::println!("混合交集受控字节：借用={}，退出控制={}，归还后唯一结果={}，峰值={}",
        snapshot.borrowed,snapshot.exit,snapshot.used-snapshot.exit,snapshot.high_water);
}

#[test]
fn published_nonaxial_tangency_preserves_both_circle_walks_and_anchors() {
    let disk=|[x,y]:[i32;2]| {
        let [a,b]=[[x-5,y],[x+5,y]];
        [[a,b],[b,a]].map(|[start,end]|DirectedFragment::Arc {
            start,end,center:[x,y],direction:Counterclockwise,
        })
    };
    let source=publish_integer_contours(&[&disk([0,0]),&disk([6,8])],None,CANCEL,0).unwrap();
    assert_eq!((source.edge_count(),source.walk_count()),(6,2));
    let far=offset_published_region(&rectangle([20,20],[24,24]),1,CANCEL).unwrap();
    let result=boolean_algebraic_regions(AlgebraicOperands::LegacyLeft(&source,&far),Difference,CANCEL,0).unwrap();
    assert_eq!((result.piece_count(),result.general_walk_count()),(6,Some(2)));
    assert_eq!(result.locate_published(vertex([3,4]),CANCEL).unwrap(),Some(Ordering::Equal));
    for center in [[0,0],[6,8]] {
        assert_eq!(result.locate_published(vertex(center),CANCEL).unwrap(),Some(Ordering::Greater));
    }

    let inputs=[Input::Legacy(&source),Input::Algebraic(&result)];
    let ledger=ledger(inputs,WORKING_SET_LIMIT);
    let mut g=Geometry::new(&ledger,CANCEL).unwrap();
    let mut seen=[false;6];
    for i in 0..result.piece_count() {
        let edge=source::read(&mut g,inputs[1],i).unwrap();
        assert!(matches!(edge.arc,Some(Counterclockwise)));
        let original=(0..source.edge_count()).find(|&j| {
            let expect=source::read(&mut g,inputs[0],j).unwrap();
            super::super::events::carrier_order(&mut g,edge.carrier,expect.carrier).unwrap()==Ordering::Equal &&
                g.cmp_point(edge.endpoints[0],expect.endpoints[0]).unwrap()==Ordering::Equal &&
                g.cmp_point(edge.endpoints[1],expect.endpoints[1]).unwrap()==Ordering::Equal
        }).expect("保留原解析弧、切点和两枚整圆锚点");
        assert!(!seen[original]);
        seen[original]=true;
    }
    assert!(seen.into_iter().all(|value|value));
}

#[test]
fn published_cross_side_opposite_partial_segment_is_split() {
    let left=rectangle([0,0],[8,4]);
    let right=rectangle([2,4],[6,8]);
    let empty=PublishedAlgebraicRegion::empty();
    let right=boolean_algebraic_regions(AlgebraicOperands::LegacyLeft(&right,&empty),Union,CANCEL,0).unwrap();
    let operands=||AlgebraicOperands::LegacyLeft(&left,&right);
    let union=boolean_algebraic_regions(operands(),Union,CANCEL,0).unwrap();
    assert_eq!((union.piece_count(),union.general_walk_count()),(8,Some(1)));
    assert_eq!(union.locate_published(vertex([4,4]),CANCEL).unwrap(),Some(Ordering::Greater));
    assert_eq!(union.locate_published(vertex([1,4]),CANCEL).unwrap(),Some(Ordering::Equal));
    let intersection=boolean_algebraic_regions(operands(),Intersection,CANCEL,0).unwrap();
    assert_eq!(intersection.piece_count(),0);
}
