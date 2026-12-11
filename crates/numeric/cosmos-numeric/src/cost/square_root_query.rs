//! 唯一十六来源及九新父/六真实08G依赖父；未知严格传播，不复制旧公式。
use super::{square_root as q,division_query,addition,arithmetic::frame};
// 08G的实际Inputs恰为old十四叶+ceil/to_usize，直接复用其构造和类型。
pub(super) use super::division_query::{Inputs,inputs};
pub(super) const fn parents(leaf:&Inputs)->[Option<u64>;15] {
    let old=&leaf.old; let dependencies=division_query::parents(leaf);
    let write=addition::write(&[old.get_mut,old.error]);
    let bits=q::bits(&[old.limbs,old.len,old.bit,leaf.ceil,old.binary,old.error]); let plan=q::plan(&[bits,old.capacity]);
    let words=q::words(&[leaf.ceil,leaf.to_usize,old.error]); let check=q::check(&[bits,old.max,old.limb,old.len,old.limbs,words,old.error]);
    let threshold=q::threshold(&[old.observe,old.len,old.read,write,old.error]); let shift2=q::shift2(&[old.observe,old.len,old.read,write,old.error]);
    // 比较本体及旧step链沿08G实际单一来源，不复制私有父公式。
    let advance=q::advance(&[old.observe,old.range_to,threshold,shift2,dependencies[7],dependencies[8],dependencies[6],old.error]);
    let work=q::work(&[old.observe,old.limbs,old.len,dependencies[5],old.bit,leaf.to_usize,old.read,advance,old.error]);
    let public=q::public(&[old.observe,check,work,dependencies[12]]);
    [bits,plan,words,check,threshold,shift2,advance,work,public,dependencies[4],dependencies[5],dependencies[6],dependencies[7],dependencies[8],dependencies[12]]
}
pub(super) const fn compute(leaf:&Inputs)->Option<u64> {let prices=parents(leaf); frame(&[],&[leaf.old.numeric,prices[1],prices[8]])}
/// 平方根余量和既有表示完整源码对象控制峰值，仅供const/inline const消费。
/// 十六来源、完整类型尺寸、乘加及非主导未知严格None；固定O(1)求值，无申请或权限变化。
/// 运行求价帧、真实存储、机器栈和平台内部成本不由此值证明。
pub const fn natural_square_root_control_cost()->Option<u64> {compute(&inputs())}
