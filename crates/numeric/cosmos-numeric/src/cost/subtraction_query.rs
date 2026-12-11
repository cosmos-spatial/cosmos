//! 减法报价沿既有表示、写入和RangeTo单一来源，不复制旧成本公式。

use super::{arithmetic::frame, subtraction as sub, addition, addition_standard,
    query, common, natural, capacity, accessors, compare};

pub(super) struct Inputs {
    pub(super) numeric: Option<u64>,
    pub(super) error: Option<u64>,
    pub(super) bit: Option<u64>,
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
    pub(super) compare: Option<u64>,
}

pub(super) const fn inputs() -> Inputs {
    let old = query::inputs();
    let observe = common::observe(old.token,old.error);
    let read = common::read(old.get,old.error);
    Inputs { numeric: query::natural_representation_control_cost(), error: old.error,
        bit: accessors::bit_len(), capacity: capacity::capacity(&[old.ceil,old.layout_factory,old.error]),
        max: accessors::max_bits(), limb: accessors::limb_capacity(old.layout_capacity), len: old.len,
        write: addition::write(&[addition_standard::get_mut_cost(old.len),old.error]),
        range_to: addition_standard::range_to_cost(old.len), observe, read,
        construct: natural::construct(&[observe,old.len,read,old.leading,old.to_u64,old.binary,old.error]),
        limbs: accessors::limbs(), compare: compare::compare(&[accessors::limbs(),old.len,compare::step(&[observe,old.len,read])]) }
}

pub(super) const fn compute(leaf: &Inputs) -> Option<u64> {
    match leaf.numeric { Some(_) => (), None => return None }
    let plan = sub::plan(&[leaf.bit,leaf.capacity]);
    let preflight = sub::preflight(&[leaf.bit,leaf.max,leaf.limb,leaf.len,leaf.error]);
    let step = sub::step(&[leaf.observe,leaf.len,leaf.read,leaf.write,leaf.error]);
    let finish = sub::finish(&[leaf.range_to,leaf.construct,leaf.bit,leaf.error]);
    let subtract = sub::sub(&[leaf.observe,preflight,leaf.compare,leaf.limbs,step,finish,leaf.error]);
    frame(&[], &[leaf.numeric,plan,subtract])
}

/// 完整08B表示能力及精确非负减法的源码对象控制峰值，只供const消费。
/// 所有来源、尺寸、受检乘加均须成功，非主导None亦严格传播；不含运行
/// 求价辅助帧、真实申请或机器栈/ABI。O(1)时间/空间，无状态或权限转移。
pub const fn natural_subtraction_control_cost() -> Option<u64> { compute(&inputs()) }
