use super::*;
use crate::algebraic::general::{WORKING_SET_LIMIT, controls, topology::Boundary};
use crate::{DirectedFragment,publish_integer_contours};
use cosmos_foundation::{CancellationToken,ErrorCode};

const CANCEL:CancellationToken<'static>=CancellationToken::empty();

#[test]
fn rejects_common_shift_of_producer_seed_and_all_face_scores() {
    let points=[[0,0],[8,0],[8,5],[0,5]];
    let lines=core::array::from_fn::<_,4,_>(|i|DirectedFragment::Segment {
        start:points[i],end:points[(i+1)%4],
    });
    let source=publish_integer_contours(&[&lines],None,CANCEL,0).unwrap();
    let ledger=ResourceLedger::new(source.borrowed_bytes().unwrap(),controls().unwrap(),
        WORKING_SET_LIMIT,WORKING_SET_LIMIT).unwrap();
    let mut g=Geometry::new(&ledger,CANCEL).unwrap();
    let fragments=Fragments::generate(&source,0,&mut g,&ledger).unwrap();
    let arrangement=Arrangement::construct(&mut g,&fragments,&ledger).unwrap();
    let mut coverage=Coverage::build(&mut g,&fragments,&arrangement,&ledger).unwrap();
    coverage.verify(&mut g,&arrangement,&fragments,&ledger).unwrap();
    assert_eq!(coverage.seeds.len(),1);
    assert!(!Boundary::extract(&arrangement,&coverage,&ledger,CANCEL).unwrap().edges.as_slice().is_empty());
    for seed in coverage.seeds.as_mut_slice() {seed.winding[0]+=1;}
    for winding in coverage.windings.as_mut_slice() {winding[0]+=1;}
    // 偏移保持旧检查的每条边差、范围和生产种子关联，却把全部外面标成材料并消除真边界。
    coverage.verify_differences(&arrangement,[offset_limit(&fragments).unwrap()],
        |i|[arrangement.atoms.as_slice()[i].delta],CANCEL).unwrap();
    assert_eq!(Boundary::extract(&arrangement,&coverage,&ledger,CANCEL).unwrap().edges.len(),0);
    let error=coverage.verify(&mut g,&arrangement,&fragments,&ledger).unwrap_err();
    assert_eq!(error.code,ErrorCode::CandidateRejected);
}

#[test]
fn rejects_shift_only_on_the_empty_operand_of_a_two_sided_overlay() {
    let points=[[0,0],[8,0],[8,5],[0,5]];
    let lines=core::array::from_fn::<_,4,_>(|i|DirectedFragment::Segment {
        start:points[i],end:points[(i+1)%4],
    });
    let source=publish_integer_contours(&[&lines],None,CANCEL,0).unwrap();
    let ledger=ResourceLedger::new(source.borrowed_bytes().unwrap(),controls().unwrap(),
        WORKING_SET_LIMIT,WORKING_SET_LIMIT).unwrap();
    let mut g=Geometry::new(&ledger,CANCEL).unwrap();
    let fragments=Fragments::generate(&source,0,&mut g,&ledger).unwrap();
    let arrangement=Arrangement::construct(&mut g,&fragments,&ledger).unwrap();
    let right=|i:usize|[0,arrangement.atoms.as_slice()[i].delta];
    let truth=0b0010;
    let expected=|[left,right]:[bool;2]|left&&!right;
    let mut coverage=Coverage::build_with(&mut g,&fragments,&arrangement,&ledger,truth,right).unwrap();
    coverage.verify_with(&mut g,&arrangement,&fragments,&ledger,expected,[1,1],right).unwrap();
    assert_eq!(Boundary::extract(&arrangement,&coverage,&ledger,CANCEL).unwrap().edges.len(),0);
    for seed in coverage.seeds.as_mut_slice() {seed.winding[0]=1;}
    for winding in coverage.windings.as_mut_slice() {winding[0]=1;}
    // 保持双方范围与每条边的相对差，篡改只可由独立绝对锚识别。
    coverage.verify_differences(&arrangement,[1,1],right,CANCEL).unwrap();
    assert_eq!(coverage.verify_with(&mut g,&arrangement,&fragments,&ledger,expected,[1,1],right).unwrap_err().code,
        ErrorCode::CandidateRejected);
}
