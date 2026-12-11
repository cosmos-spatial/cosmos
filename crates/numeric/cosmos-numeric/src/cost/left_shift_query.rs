//! 左移只绑定既有表示/写入/标准链及完整u64到usize来源，不复制旧公式。

use cosmos_foundation::checked_u64_to_usize_control_cost;
use super::{arithmetic::frame, left_shift as shl, addition, addition_query};

pub(super) struct Inputs {
    pub(super) numeric: Option<u64>,
    pub(super) error: Option<u64>,
    pub(super) bit: Option<u64>,
    pub(super) binary: Option<u64>,
    pub(super) capacity: Option<u64>,
    pub(super) max: Option<u64>,
    pub(super) limb: Option<u64>,
    pub(super) len: Option<u64>,
    pub(super) write: Option<u64>,
    pub(super) range_to: Option<u64>,
    pub(super) observe: Option<u64>,
    pub(super) read: Option<u64>,
    pub(super) construct: Option<u64>,
    pub(super) limbs: Option<u64>,
    pub(super) to_usize: Option<u64>,
}
pub(super) const fn inputs() -> Inputs {
    let old = addition_query::inputs();
    Inputs { numeric:old.numeric,error:old.error,bit:old.bit,binary:old.binary,capacity:old.capacity,
        max:old.max,limb:old.limb,len:old.len,write:addition::write(&[old.get_mut,old.error]),
        range_to:old.range_to,observe:old.observe,read:old.read,construct:old.construct,
        limbs:old.limbs,to_usize:checked_u64_to_usize_control_cost() }
}
pub(super) const fn compute(leaf: &Inputs) -> Option<u64> {
    let bits = shl::bits(&[leaf.limbs,leaf.len,leaf.bit,leaf.binary,leaf.error]);
    let plan = shl::plan(&[bits,leaf.capacity]);
    let preflight = shl::preflight(&[bits,leaf.max,leaf.limb,leaf.len,leaf.error]);
    let step = shl::step(&[leaf.observe,leaf.len,leaf.read,leaf.write,leaf.error]);
    let finish = shl::finish(&[leaf.write,leaf.range_to,leaf.construct,leaf.bit,leaf.error]);
    let shifted = shl::shl(&[leaf.observe,preflight,leaf.limbs,leaf.len,leaf.to_usize,step,finish,leaf.error]);
    frame(&[], &[leaf.numeric,plan,shifted])
}

/// 08B表示能力及精确左移的完整源码对象控制峰值；只供const消费。
/// 所有必需来源、尺寸及受检乘加均须成功，非主导None、0×None亦传播。
/// O(1)时间/空间，无申请或权限变化，不包含运行求价帧或机器栈/ABI证明。
pub const fn natural_left_shift_control_cost() -> Option<u64> { compute(&inputs()) }
