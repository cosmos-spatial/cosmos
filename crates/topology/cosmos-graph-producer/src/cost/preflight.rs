//! J06B 查询执行；不调用扫描、写入或业务报价，只消费 Schema 静态包络。
use super::{frames as h, arithmetic::{sum, maximum}};
/// const 数值包络，K 仅 Sized；未知/溢出为 None，O(1)，无申请或共享状态。
pub(crate) const fn directed_query_planning_control_cost<K>() -> Option<u64> {
    quote(cosmos_graph_schema::owned_source_tree_preflight_control_cost::<K>())
}
const fn quote(g: Option<u64>) -> Option<u64> { chain(h::query(), &[g]) }
/// 完整父加全部必需子峰值；N 项 O(N)/O(1)，仅 const，无未知替零。
const fn chain(parent: Option<u64>, children: &[Option<u64>]) -> Option<u64> {
    sum(&[(1, parent), (1, maximum(children))])
}

/// 返回本图五项 Producer 查询执行的受控控制对象字节包络。
///
/// 必须 const/inline const 消费；完整 Schema 静态来源或受检加法失败返回 None。
/// 不构造数据、不调用扫描/写入/旧业务总价，不授予资源或发布资格；消费者运行期父另计。
/// 固定闭包时间/额外空间 O(1)，无申请、借用或共享状态；机器栈与平台内部成本另验。
pub const fn directed_renumbered_graph_query_planning_control_cost() -> Option<u64> {
    from_schema(cosmos_graph_schema::directed_renumbered_graph_preflight_control_cost())
}

/// 正常出口的真实 Schema 来源接缝；五项各自严格 H+G，未知不转零。
const fn from_schema(g: Option<u64>) -> Option<u64> { maximum(&graph_nodes(g)) }

/// 同序返回 J06B、JP09C、JP09D、JP09E、JP09F；原 H 只作所属数值重导出。
const fn graph_nodes(g: Option<u64>) -> [Option<u64>; 5] {
    [chain(h::query(), &[g]),
     chain(crate::u64_columns::query_frame(), &[g]),
     chain(crate::origins::query_frame(), &[g]),
     chain(crate::reference_columns::query_frame(), &[g]),
     chain(crate::endpoint_columns::query_frame(), &[g])]
}


#[cfg(test)]
#[path = "preflight_contract.rs"]
mod contract;
