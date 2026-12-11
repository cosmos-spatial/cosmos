//! 真实规范输入准备；临时整数、gcd、商余及容量在比较宿主前结束。
use crate::{IntegerSign,RationalRef,natural_from_canonical_limbs,integer_from_parts,
    rational_normalization_capacity,normalize_rational};
use cosmos_foundation::CancellationToken;
/// 将固定自然幅值及符号通过真正规范化写入两份独占输出，仅借输出返回。
/// 测试准备允许申请临时 Vec；这些临时量全部在被测比较/账目入口前释放。
/// n/d 为输入字数，时间沿规范化保守 O(max(n,d)^3)，临时存储 O(max(n,d))。
/// 正分母非空；零分子只配 Zero。无共享可写状态，失败直接令准备测试失败。
pub(super) fn normalized<'n,'d>(
    n:&[u32],sign:IntegerSign,d:&[u32],qn:&'n mut[u32],qd:&'d mut[u32],
)->RationalRef<'n,'d> {
    let token=CancellationToken::empty();
    let numerator=integer_from_parts(sign,natural_from_canonical_limbs(n,token).unwrap(),token).unwrap();
    let denominator=integer_from_parts(IntegerSign::Positive,natural_from_canonical_limbs(d,token).unwrap(),token).unwrap();
    let (nc,dc,gc,sc)=rational_normalization_capacity(&numerator,&denominator).unwrap();
    let mut g=std::vec![u32::MAX;gc.limb_capacity()];
    let mut x=std::vec![u32::MAX;sc.limb_capacity()];
    let mut y=std::vec![u32::MAX;sc.limb_capacity()];
    let mut z=std::vec![u32::MAX;sc.limb_capacity()];
    normalize_rational(&numerator,&denominator,qn,qd,&mut g,&mut x,&mut y,&mut z,&nc,&dc,&gc,&sc,token).unwrap()
}
