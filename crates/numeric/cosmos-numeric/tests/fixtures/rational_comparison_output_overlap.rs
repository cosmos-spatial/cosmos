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
/// 两个产品必须在同一调用内互斥，第一积不能被第二积覆盖。
pub fn reject_output_overlap() {
    let mut n=[0];let mut d=[0];let rational=prepared(&mut n,&mut d);
    let (p,q)=rational_compare_capacity(&rational,&rational).unwrap();
    let state=CancellationState::new();let mut product=[0];
    let _=compare_rational(&rational,&rational,&mut product,&mut product,&p,&q,state.token()); // RBF08L_OUTPUT_OVERLAP_TARGET
}