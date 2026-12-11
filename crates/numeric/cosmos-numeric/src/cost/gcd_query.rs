//! 复用十四旧来源和完整division来源；None商/零分支也严格保留全部依赖。
use super::{gcd as g,addition,addition_query,division_query,arithmetic::frame};
pub(super) struct Inputs {pub(super) old:addition_query::Inputs,pub(super) division:Option<u64>}
pub(super) const fn inputs()->Inputs {Inputs {old:addition_query::inputs(),division:division_query::natural_division_control_cost()}}
pub(super) const fn parents(leaf:&Inputs)->[Option<u64>;12] {
    let old=&leaf.old; let write=addition::write(&[old.get_mut,old.error]);
    let bits=g::bits(&[old.bit,old.binary,old.error]); let plan=g::plan(&[bits,old.capacity]);
    let check=g::check(&[bits,old.max,old.limb,old.len,old.error]);
    let copy_step=g::copy_step(&[old.observe,old.len,old.read,write,old.error]); let copy=g::copy(&[old.len,copy_step]);
    let prefix=g::prefix(&[old.range_to,old.construct,old.bit,old.error]);
    let remainder=g::remainder(&[old.observe,leaf.division,old.max,old.limb,old.len,old.limbs,old.error]);
    let pack=g::pack(&[old.range_to,old.error]);
    let finish_short=g::finish_short(&[old.len,write,old.error,old.observe]);
    let short=g::short(&[pack,old.observe,finish_short]);
    let work=g::work(&[old.observe,prefix,remainder,short]); let public=g::public(&[old.observe,check,old.limbs,copy,work,prefix]);
    [bits,plan,check,copy_step,copy,prefix,remainder,pack,finish_short,short,work,public]
}
pub(super) const fn compute(leaf:&Inputs)->Option<u64> {let p=parents(leaf); frame(&[],&[leaf.old.numeric,leaf.division,p[1],p[11]])}
/// 精确非负gcd和已批准表示/商余的完整源码对象控制峰值，只供const消费。
/// 十五来源、完整聚合尺寸、乘加任一未知/溢出均None；不抹去非主导未知。
/// 固定O(1)求值空间/时间，无分配/权限变化；不含运行求价帧、存储或机器栈。
pub const fn natural_gcd_control_cost()->Option<u64> {compute(&inputs())}
