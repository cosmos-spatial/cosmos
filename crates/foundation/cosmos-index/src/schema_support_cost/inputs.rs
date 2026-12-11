//! const期间收集准确列出的链，保留每个Option供实际聚合器逐项受检。

use crate::u64_cost::{domain, layout, leaves, loan, old_query, planning_leaves};

#[derive(Clone, Copy)]
pub(super) struct Inputs {
    pub scalar: [Option<u64>; 14],
    pub domain: [Option<u64>; 8],
    pub layout: [Option<u64>; 3],
    pub loan: [Option<u64>; 3],
    pub two_buffer_cost_query: Option<u64>,
}

/// 完整求值所有实际依赖，再交聚合；任一共享组失败即整个None。
/// V/E仅参与实际类型布局，不要求实例、生命周期或任何trait。时间与空间
/// O(1)，无分配或共享状态；辅助表只在具名const消费者求值，不计为运行帧。
pub(super) const fn compute<V, E>() -> Option<Inputs> {
    let leaf = take_cost!(leaves::compute());
    let planning = take_cost!(planning_leaves::compute(&leaf));
    let vertex = take_cost!(domain::compute::<V>(&leaf));
    let edge = take_cost!(domain::compute::<E>(&leaf));
    let buffer = take_cost!(loan::compute::<u64>());
    Some(Inputs {
        scalar: [Some(leaf.error),Some(leaf.observe),Some(leaf.token),Some(leaf.read),
            Some(leaf.to_u64),Some(leaf.to_usize),Some(leaf.base_to_u64),Some(leaf.base_to_usize),
            Some(planning.base_add),Some(planning.base_mul),Some(planning.base_sub),
            Some(planning.slice_len),Some(planning.size_of_u64),Some(planning.ok_or)],
        domain: [Some(vertex.new),Some(vertex.len),Some(vertex.position),Some(vertex.resolve),
            Some(edge.new),Some(edge.len),Some(edge.position),Some(edge.resolve)],
        layout: [layout::compute::<u64>(),layout::capacity_query::<u64>(),layout::allocation_query::<u64>()],
        loan: [Some(buffer.len),Some(buffer.append),Some(buffer.slice)],
        two_buffer_cost_query: old_query::compute(),
    })
}
