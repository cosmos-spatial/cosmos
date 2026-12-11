//! 复用 08B 单一费用来源并组合加法完整查询；不扩大旧生产可见性。

use super::{arithmetic::frame, addition as a, addition_standard as s,
    query, common, natural, capacity, accessors};

pub(super) struct Inputs {
    pub(super) numeric: Option<u64>,
    pub(super) error: Option<u64>,
    pub(super) bit: Option<u64>,
    pub(super) binary: Option<u64>,
    pub(super) capacity: Option<u64>,
    pub(super) max: Option<u64>,
    pub(super) limb: Option<u64>,
    pub(super) len: Option<u64>,
    pub(super) get_mut: Option<u64>,
    pub(super) range_to: Option<u64>,
    pub(super) observe: Option<u64>,
    pub(super) read: Option<u64>,
    pub(super) construct: Option<u64>,
    pub(super) limbs: Option<u64>,
}

pub(super) const fn inputs() -> Inputs {
    let old = query::inputs();
    let observe = common::observe(old.token,old.error);
    let read = common::read(old.get,old.error);
    Inputs { numeric: query::natural_representation_control_cost(), error: old.error,
        bit: accessors::bit_len(), binary: old.binary,
        capacity: capacity::capacity(&[old.ceil,old.layout_factory,old.error]),
        max: accessors::max_bits(), limb: accessors::limb_capacity(old.layout_capacity),
        len: old.len, get_mut: s::get_mut_cost(old.len), range_to: s::range_to_cost(old.len),
        observe, read, construct: natural::construct(&[observe,old.len,read,old.leading,old.to_u64,old.binary,old.error]),
        limbs: accessors::limbs() }
}

pub(super) const fn compute(leaf: &Inputs) -> Option<u64> {
    match leaf.numeric { Some(_) => (), None => return None }
    let bits = a::bits(&[leaf.bit,leaf.binary,leaf.error]);
    let plan = a::plan(&[bits,leaf.capacity]);
    let preflight = a::preflight(&[bits,leaf.max,leaf.limb,leaf.len,leaf.error]);
    let write = a::write(&[leaf.get_mut,leaf.error]);
    let step = a::step(&[leaf.observe,leaf.len,leaf.read,write,leaf.error]);
    let finish = a::finish(&[write,leaf.range_to,leaf.construct,leaf.bit,leaf.error]);
    let add = a::add(&[leaf.observe,preflight,leaf.limbs,step,finish]);
    frame(&[], &[leaf.numeric,plan,add])
}

/// 精确自然数加法与完整 08B 表示能力的源码对象控制峰值。
/// 所有必需来源须完整 Some，任何 None/尺寸/乘加溢出均为 None；
/// 只供 const/inline const 消费，不覆盖运行求价帧、真实申请或机器栈/ABI。
/// 固定 O(1) 时间/空间，不申请、不改变状态或签发任何数学/资源凭据。
pub const fn natural_addition_control_cost() -> Option<u64> { compute(&inputs()) }
