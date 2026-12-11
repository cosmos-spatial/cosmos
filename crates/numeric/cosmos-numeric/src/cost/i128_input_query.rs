//! 八个真实来源及完整旧支持的严格 const 聚合，不形成运行期报价包装。

use super::{arithmetic::frame, accessors, addition, addition_standard, common,
    i128_input, integer, integer_query, natural, query};

pub(super) struct Inputs {
    pub(super) numeric_complete: Option<u64>,
    pub(super) integer_complete: Option<u64>,
    pub(super) error: Option<u64>,
    pub(super) observe: Option<u64>,
    pub(super) write: Option<u64>,
    pub(super) range_to: Option<u64>,
    pub(super) natural_factory: Option<u64>,
    pub(super) integer_factory: Option<u64>,
}

pub(super) const fn inputs() -> Inputs {
    let old = query::inputs();
    let observe = common::observe(old.token, old.error);
    let read = common::read(old.get, old.error);
    Inputs {
        numeric_complete: query::natural_representation_control_cost(),
        integer_complete: integer_query::integer_representation_control_cost(),
        error: old.error, observe,
        write: addition::write(&[addition_standard::get_mut_cost(old.len), old.error]),
        range_to: addition_standard::range_to_cost(old.len),
        natural_factory: natural::construct(&[observe, old.len, read, old.leading, old.to_u64, old.binary, old.error]),
        integer_factory: integer::construct(&[observe, accessors::limbs(), old.len, old.error]),
    }
}

pub(super) const fn parents(leaf: &Inputs) -> [Option<u64>; 4] {
    let denominator = i128_input::denominator(&[leaf.observe, leaf.error]);
    let write = i128_input::write(&[leaf.write]);
    let prefix = i128_input::prefix(&[leaf.range_to, leaf.error]);
    let bind = i128_input::bind(&[leaf.observe, write, prefix, leaf.natural_factory, leaf.integer_factory]);
    [denominator, write, prefix, bind]
}

pub(super) const fn compute(leaf: &Inputs) -> Option<u64> {
    let parent = parents(leaf);
    frame(&[], &[leaf.numeric_complete, leaf.integer_complete, parent[0], parent[1], parent[2], parent[3]])
}

/// 完整旧自然数/整数支持和四个输入父的源码对象控制峰值。
/// 八来源、完整尺寸及所有父子加法严格传播 None/溢出，包括非主导旧 ceil 分支。
/// 固定 O(1) 时间/空间、无分配；只供 const/inline const 消费，不认证 E0、预算或机器栈。
pub(crate) const fn i128_input_control_cost() -> Option<u64> { compute(&inputs()) }
