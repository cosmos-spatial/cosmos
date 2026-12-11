//! 沿既有14叶单一来源与严格最大值组合乘法，不复制标准链。
use super::{addition,addition_query,arithmetic::frame,multiplication as mul};
pub(super) const fn compute(leaf:&addition_query::Inputs)->Option<u64> {
    match leaf.numeric {Some(_)=>(),None=>return None}
    let write=addition::write(&[leaf.get_mut,leaf.error]);
    let bits=mul::bits(&[leaf.limbs,leaf.len,leaf.bit,leaf.binary,leaf.error]);
    let plan=mul::plan(&[bits,leaf.capacity]);
    let preflight=mul::preflight(&[bits,leaf.max,leaf.limb,leaf.len,leaf.limbs,leaf.error]);
    let clear=mul::clear(&[leaf.observe,leaf.len,write,leaf.error]);
    let step=mul::step(&[leaf.observe,leaf.len,leaf.read,write,leaf.error]);
    let finish=mul::finish(&[leaf.len,leaf.read,leaf.range_to,leaf.construct,leaf.bit,leaf.error]);
    let product=mul::mul(&[leaf.observe,preflight,leaf.limbs,leaf.len,clear,step,finish,leaf.error]);
    frame(&[],&[leaf.numeric,plan,product])
}
/// 精确乘法及08B表示的完整源码对象控制峰值，仅供const/inline const消费。
/// 全部必需来源/尺寸/乘加均须成功；任何None含非主导未知严格传播。
/// O(1)时间/空间，无申请或权限变化，不涵盖运行求价帧/机器栈/实际存储。
pub const fn natural_multiplication_control_cost()->Option<u64> {compute(&addition_query::inputs())}
