//! 真实来源绑定及完整严格总报价；无运行期 Result 包装。

use cosmos_foundation::{error_new_control_cost, cancellation_token_control_cost,
    checked_usize_to_u64_control_cost, checked_u64_binary_control_cost, checked_ceil_div_control_cost};
use cosmos_memory::{buffer_layout_for_capacity_control_cost, buffer_layout_capacity_control_cost};
use super::{arithmetic::frame, standard, common, natural, compare, capacity, accessors};

pub(super) struct Inputs {
    pub(super) error: Option<u64>,
    pub(super) token: Option<u64>,
    pub(super) to_u64: Option<u64>,
    pub(super) binary: Option<u64>,
    pub(super) ceil: Option<u64>,
    pub(super) layout_factory: Option<u64>,
    pub(super) layout_capacity: Option<u64>,
    pub(super) len: Option<u64>,
    pub(super) get: Option<u64>,
    pub(super) leading: Option<u64>,
}

pub(super) const fn inputs() -> Inputs {
    Inputs { error: error_new_control_cost(), token: cancellation_token_control_cost(),
        to_u64: checked_usize_to_u64_control_cost(), binary: checked_u64_binary_control_cost(),
        ceil: checked_ceil_div_control_cost(), layout_factory: buffer_layout_for_capacity_control_cost::<u32>(),
        layout_capacity: buffer_layout_capacity_control_cost::<u32>(), len: standard::len_cost(),
        get: standard::get_cost(), leading: standard::leading_cost() }
}

pub(super) const fn compute(leaf: &Inputs) -> Option<u64> {
    let observe = common::observe(leaf.token, leaf.error);
    let read = common::read(leaf.get, leaf.error);
    let construct = natural::construct(&[observe,leaf.len,read,leaf.leading,leaf.to_u64,leaf.binary,leaf.error]);
    let step = compare::step(&[observe,leaf.len,read]);
    let compare = compare::compare(&[accessors::limbs(),leaf.len,step]);
    let capacity = capacity::capacity(&[leaf.ceil,leaf.layout_factory,leaf.error]);
    frame(&[], &[construct,compare,capacity,accessors::limbs(),accessors::bit_len(),
        accessors::max_bits(),accessors::limb_capacity(leaf.layout_capacity),accessors::allocation_layout()])
}

/// 构造、比较、容量及五访问器的完整源码对象控制峰值。
/// 任一必需来源未知或尺寸/乘加不可表示均为 None，包括非主导项及零乘未知。
/// 消费者须 const/inline const 求值；本函数没有额外运行包装，不含运行期
/// 求值本报价函数的辅助帧。固定 O(1) 时间/空间，无分配、状态或权限转移。
/// 标准链止于具名 intrinsic；该数值不是机器栈/ABI/spill、资源准入或数学认证。
pub const fn natural_representation_control_cost() -> Option<u64> { compute(&inputs()) }
