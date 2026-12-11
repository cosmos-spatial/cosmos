//! 六个实际来源及完整旧表示支持的严格整数桥接报价，无运行期包装。

use super::{arithmetic::frame, accessors, common, compare, integer, query};

pub(super) struct Inputs {
    pub(super) numeric_complete: Option<u64>,
    pub(super) error: Option<u64>,
    pub(super) observe: Option<u64>,
    pub(super) limbs: Option<u64>,
    pub(super) len: Option<u64>,
    pub(super) natural_compare: Option<u64>,
}

pub(super) const fn inputs() -> Inputs {
    let old = query::inputs();
    let observe = common::observe(old.token, old.error);
    let read = common::read(old.get, old.error);
    let step = compare::step(&[observe, old.len, read]);
    let natural_compare = compare::compare(&[accessors::limbs(), old.len, step]);
    Inputs { numeric_complete: query::natural_representation_control_cost(), error: old.error,
        observe, limbs: accessors::limbs(), len: old.len, natural_compare }
}

pub(super) const fn parents(leaf: &Inputs) -> [Option<u64>; 4] {
    let sign = integer::sign();
    let magnitude = integer::magnitude();
    [sign, magnitude, integer::construct(&[leaf.observe,leaf.limbs,leaf.len,leaf.error]),
        integer::compare(&[leaf.observe,sign,magnitude,leaf.natural_compare])]
}

pub(super) const fn compute(leaf: &Inputs) -> Option<u64> {
    let parent = parents(leaf);
    frame(&[], &[leaf.numeric_complete,parent[0],parent[1],parent[2],parent[3]])
}

/// 完整旧自然数表示支持和四个整数桥接父的源码对象控制峰值。
/// 所有六来源、完整类型尺寸、乘加及串行最大值严格传播未知或溢出，
/// 包括整数不直接调用的旧容量来源。消费者仅以const/inline const求值；
/// 固定O(1)时间/空间，无申请或运行期业务帧，不代表机器栈、ABI或资源准入。
pub const fn integer_representation_control_cost() -> Option<u64> { compute(&inputs()) }
