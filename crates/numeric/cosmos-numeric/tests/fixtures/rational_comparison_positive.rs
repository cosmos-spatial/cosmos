#![forbid(unsafe_code)]
//! 使用真实规范化准备的有理比较借用合同；不构造私有字段。
use cosmos_foundation::{CancellationState,CancellationToken};
use cosmos_numeric::{IntegerSign,RationalRef,integer_from_parts,natural_from_canonical_limbs,
    normalize_rational,rational_normalization_capacity,rational_compare_capacity,compare_rational};
fn prepared<'n,'d>(n:&'n mut[u32],d:&'d mut[u32])->RationalRef<'n,'d> {
    let t=CancellationToken::empty();
    let ni=integer_from_parts(IntegerSign::Positive,natural_from_canonical_limbs(&[2],t).unwrap(),t).unwrap();
    let di=integer_from_parts(IntegerSign::Positive,natural_from_canonical_limbs(&[3],t).unwrap(),t).unwrap();
    let (nc,dc,gc,sc)=rational_normalization_capacity(&ni,&di).unwrap();
    let mut g=[0];let mut x=[0];let mut y=[0];let mut z=[0];
    normalize_rational(&ni,&di,n,d,&mut g,&mut x,&mut y,&mut z,&nc,&dc,&gc,&sc,t).unwrap()
}
/// 标量在输入/容量/token/工作片结束后仍可使用；共享输入及工作片立即复用均合法。
pub fn scalar_and_alias()->core::cmp::Ordering {
    let scalar={
        let mut n=[0];let mut d=[0];let rational=prepared(&mut n,&mut d);
        let (p,q)=rational_compare_capacity(&rational,&rational).unwrap();
        let state=CancellationState::new();let mut po=[0];let mut qo=[0];
        let order=compare_rational(&rational,&rational,&mut po,&mut qo,&p,&q,state.token()).unwrap();
        po.fill(11);qo.fill(12);n.fill(13);d.fill(14);
        order
    };
    scalar
}