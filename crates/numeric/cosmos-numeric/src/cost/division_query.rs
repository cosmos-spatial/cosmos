//! 复用旧十四叶并增加ceil和u64到usize；未知严格传播，不复制私有来源。
use cosmos_foundation::{checked_ceil_div_control_cost,checked_u64_to_usize_control_cost};
use super::{division as d,addition,addition_query,compare,arithmetic::frame};
pub(super) struct Inputs {pub(super) old:addition_query::Inputs,pub(super) ceil:Option<u64>,pub(super) to_usize:Option<u64>}
pub(super) const fn inputs()->Inputs {Inputs {old:addition_query::inputs(),ceil:checked_ceil_div_control_cost(),to_usize:checked_u64_to_usize_control_cost()}}
pub(super) const fn parents(leaf:&Inputs)->[Option<u64>;14] {
    let old=&leaf.old;
    let write=addition::write(&[old.get_mut,old.error]); let old_compare=compare::step(&[old.observe,old.len,old.read]);
    let bits=d::bits(&[old.limbs,old.len,old.bit,old.binary,old.error]);
    let plan=d::plan(&[bits,old.capacity]);
    let words=d::words(&[leaf.ceil,leaf.to_usize,old.error]);
    let preflight=d::preflight(&[bits,old.max,old.limb,old.len,old.limbs,words,old.error]);
    let clear_step=d::clear_step(&[old.observe,old.len,write,old.error]); let clear=d::clear(&[clear_step]);
    let shift=d::shift(&[old.observe,old.len,old.read,write,old.error]);
    let compared=d::compare(&[old.range_to,old_compare,old.error]);
    let sub=d::sub(&[old.observe,old.len,old.read,write,old.error]);
    let advance=d::advance(&[old.observe,shift,compared,sub,old.error]);
    let qbit=d::qbit(&[old.len,old.read,write,old.error]);
    let word = d::word(&[old.len, clear, old.observe, old.read, write, old.error]);
    let prefix = d::prefix(&[leaf.to_usize, old.len, old.observe, old.read, write, old.error]);
    let work=d::work(&[old.observe,old.limbs,old.len,clear,old.bit,leaf.to_usize,old.read,advance,qbit,old.error,word,prefix]);
    let finish=d::finish(&[old.len,old.range_to,old.construct,old.bit,old.error]);
    let public=d::public(&[old.observe,preflight,work,finish]);
    [bits,plan,preflight,words,clear_step,clear,shift,compared,sub,advance,qbit,work,finish,public]
}
pub(super) const fn compute(leaf:&Inputs)->Option<u64> {let prices=parents(leaf); frame(&[],&[leaf.old.numeric,prices[1],prices[13]])}
/// 商余及既有表示完整源码对象控制峰值，仅供const/inline const消费。
/// 任一来源、尺寸或乘加未知/溢出均None，包括None商目标和零分支未执行的来源。
/// O(1)时间/空间，无申请或权限变化；不含运行求价帧、真实存储或机器栈。
pub const fn natural_division_control_cost()->Option<u64> {compute(&inputs())}
