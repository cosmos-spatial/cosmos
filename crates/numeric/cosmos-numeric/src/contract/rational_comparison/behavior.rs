//! 有限符号/交叉等式、多字差一、完整预检和输入保持；不重旧算术矩阵。
use crate::{IntegerSign,NaturalCapacity,compare_rational,rational_compare_capacity};
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,Result};
use core::cmp::Ordering;
use super::prepare::normalized;
fn sign(v:i128)->IntegerSign {
    if v<0 {IntegerSign::Negative} else if v==0 {IntegerSign::Zero} else {IntegerSign::Positive}
}
fn error<T>(result:Result<T>,expected:ErrorCode) {
    match result {Err(e)=>{assert_eq!(e.code,expected);assert_eq!((e.stage,e.input_index),(None,None));},
        Ok(_)=>panic!("应返回完整原错误")}
}
fn small_compare(n:i128,d:u32,m:i128,e:u32)->Ordering {
    let nb=[n.unsigned_abs() as u32]; let mb=[m.unsigned_abs() as u32];
    let mut ln=[u32::MAX]; let mut ld=[u32::MAX]; let mut rn=[u32::MAX]; let mut rd=[u32::MAX];
    let left=normalized(if n==0 {&[]} else {&nb},sign(n),&[d],&mut ln,&mut ld);
    let right=normalized(if m==0 {&[]} else {&mb},sign(m),&[e],&mut rn,&mut rd);
    let (p,q)=rational_compare_capacity(&left,&right).unwrap();
    let mut po=std::vec![u32::MAX;p.limb_capacity()]; let mut qo=std::vec![u32::MAX;q.limb_capacity()];
    let order=compare_rational(&left,&right,&mut po,&mut qo,&p,&q,CancellationToken::empty()).unwrap();
    assert_eq!(order,(n*i128::from(e)).cmp(&(m*i128::from(d))));
    order
}
#[test]
fn nine_signs_same_sign_cross_and_real_normalized_equality() {
    for n in [-1_i128,0,1] {for m in [-1_i128,0,1] {assert_eq!(small_compare(n,1,m,1),n.cmp(&m));}}
    assert_eq!(small_compare(2,3,3,5),Ordering::Greater);
    assert_eq!(small_compare(-2,3,-3,5),Ordering::Less);
    assert_eq!(small_compare(2,4,1,2),Ordering::Equal);
    assert_eq!(small_compare(-2,4,-1,2),Ordering::Equal);
}
#[test]
fn multiword_cross_difference_one_is_exact_and_negative_reverses() {
    // 2(2^160+1)−(2^161+1)=1；两输入互素，不能截断至u128。
    let n=[1,0,0,0,0,1]; let d=[1,0,0,0,0,2];
    for s in [IntegerSign::Positive,IntegerSign::Negative] {
        let mut ln=[u32::MAX;6]; let mut ld=[u32::MAX;6]; let mut rn=[u32::MAX];let mut rd=[u32::MAX];
        let left=normalized(&n,s,&d,&mut ln,&mut ld);
        let right=normalized(&[1],s,&[2],&mut rn,&mut rd);
        let (p,q)=rational_compare_capacity(&left,&right).unwrap();
        let mut po=std::vec![u32::MAX;p.limb_capacity()]; let mut qo=std::vec![u32::MAX;q.limb_capacity()];
        let order=compare_rational(&left,&right,&mut po,&mut qo,&p,&q,CancellationToken::empty()).unwrap();
        assert_eq!(order,match s {IntegerSign::Positive=>Ordering::Greater,IntegerSign::Negative=>Ordering::Less,IntegerSign::Zero=>unreachable!()});
        assert_eq!(po.as_slice(),&[2,0,0,0,0,2]);
        assert_eq!(qo.as_slice(),&[1,0,0,0,0,2]);
        assert_eq!(left.numerator().magnitude().limbs(),&n);assert_eq!(left.denominator().limbs(),&d);
    }
    assert_eq!(n,[1,0,0,0,0,1]);assert_eq!(d,[1,0,0,0,0,2]);
}
#[test]
fn readonly_alias_and_scalar_survives_every_borrow_then_outputs_reusable() {
    let scalar={
        let mut qn=[u32::MAX];let mut qd=[u32::MAX];
        let state=CancellationState::new();
        let rational=normalized(&[2],IntegerSign::Positive,&[3],&mut qn,&mut qd);
        let (p,q)=rational_compare_capacity(&rational,&rational).unwrap();
        let mut po=[u32::MAX];let mut qo=[u32::MAX];
        let order=compare_rational(&rational,&rational,&mut po,&mut qo,&p,&q,state.token()).unwrap();
        po.fill(41);qo.fill(42);assert_eq!((po,qo),([41],[42]));
        assert_eq!(rational.numerator().magnitude().limbs(),&[2]);assert_eq!(rational.denominator().limbs(),&[3]);
        qn[0]=43;qd[0]=44;assert_eq!((qn,qd),([43],[44]));order
    };
    assert_eq!(scalar,Ordering::Equal);
}
#[test]
fn preflight_two_bit_licenses_and_full_initialized_capacities_precede_all_writes() {
    let mut ln=[0];let mut ld=[0];let mut rn=[0];let mut rd=[0];
    let left=normalized(&[2],IntegerSign::Positive,&[3],&mut ln,&mut ld);
    let right=normalized(&[3],IntegerSign::Positive,&[5],&mut rn,&mut rd);
    let (p,q)=rational_compare_capacity(&left,&right).unwrap();
    assert_eq!((p.max_bits(),q.max_bits()),(5,4));
    let p_short=NaturalCapacity::for_max_bits(4).unwrap();let q_short=NaturalCapacity::for_max_bits(3).unwrap();
    let oversized=NaturalCapacity::for_max_bits(65).unwrap();
    for (pc,qc,pl,ql) in [(&p_short,&q,1,1),(&p,&q_short,1,1),(&p,&q,0,1),(&p,&q,1,0),(&oversized,&q,1,1),(&p,&oversized,1,1)] {
        let mut po=[91];let mut qo=[92];
        error(compare_rational(&left,&right,&mut po[..pl],&mut qo[..ql],pc,qc,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);
        assert_eq!((po,qo),([91],[92]));
    }
    assert_eq!(left.numerator().magnitude().limbs(),&[2]);assert_eq!(left.denominator().limbs(),&[3]);
    assert_eq!(right.numerator().magnitude().limbs(),&[3]);assert_eq!(right.denominator().limbs(),&[5]);
}
#[test]
fn preflight_zero_and_sign_shortcuts_still_check_then_precancel_wins() {
    for (n,m) in [(0_i32,1_i32),(1,-1),(-1,0),(0,0)] {
        let nb=[n.unsigned_abs()];let mb=[m.unsigned_abs()];
        let mut ln=[0];let mut ld=[0];let mut rn=[0];let mut rd=[0];
        let left=normalized(if n==0 {&[]} else {&nb},sign(i128::from(n)),&[1],&mut ln,&mut ld);
        let right=normalized(if m==0 {&[]} else {&mb},sign(i128::from(m)),&[1],&mut rn,&mut rd);
        let (p,q)=rational_compare_capacity(&left,&right).unwrap();
        let mut po=[91];let mut qo=[92];
        error(compare_rational(&left,&right,&mut po,&mut qo[..0],&p,&q,CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);
        assert_eq!((po,qo),([91],[92]));
        let state=CancellationState::new();state.request_cancel();
        error(compare_rational(&left,&right,&mut po[..0],&mut qo[..0],&p,&q,state.token()),ErrorCode::Cancelled);
        assert_eq!((po,qo),([91],[92]));
    }
}
