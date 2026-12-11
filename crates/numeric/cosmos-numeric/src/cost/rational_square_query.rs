//! 十一真实来源的受控投影及严格五父组合，不扩旧权限。
use super::{addition_query,arithmetic::frame,rational_square as r};
pub(super) struct Inputs {
    pub(super) numeric:Option<u64>,pub(super) error:Option<u64>,pub(super) capacity:Option<u64>,
    pub(super) max:Option<u64>,pub(super) limb:Option<u64>,pub(super) len:Option<u64>,pub(super) observe:Option<u64>,
    pub(super) limbs:Option<u64>,pub(super) integer:Option<u64>,pub(super) rational:Option<u64>,pub(super) sqrt:Option<u64>,
}
pub(super) const fn inputs()->Inputs {
    let old=addition_query::inputs();
    Inputs {numeric:old.numeric,error:old.error,capacity:old.capacity,max:old.max,limb:old.limb,len:old.len,
        observe:old.observe,limbs:old.limbs,integer:super::integer_representation_control_cost(),
        rational:super::rational_normalization_control_cost(),sqrt:super::natural_square_root_control_cost()}
}
pub(super) const fn parents(l:&Inputs)->[Option<u64>;5] {
    let bits=r::bits(&[l.rational,l.integer,l.sqrt]);
    let plan=r::plan(&[bits,l.capacity]);
    let check=r::check(&[bits,l.max,l.limb,l.len,l.error]);
    let natural=r::natural(&[l.sqrt,l.limbs,l.len]);
    let public=r::public(&[l.observe,check,l.rational,l.integer,natural]);
    [bits,plan,check,natural,public]
}
pub(super) const fn compute(l:&Inputs)->Option<u64> {
    let p=parents(l);frame(&[],&[l.numeric,l.integer,l.rational,l.sqrt,p[1],p[4]])
}
/// 五父与十一完整来源的源码对象控制上界；完整整数/规范化/sqrt家族为保守来源。
/// 任一未知、尺寸或受检乘加溢出均None；仅const消费，无申请，不代机器栈或平台成本。
/// 固定O(1)，不建立资格、分配、共享可写状态或最小费用承诺。
pub const fn rational_square_control_cost()->Option<u64> {compute(&inputs())}
