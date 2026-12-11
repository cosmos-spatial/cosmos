//! 本图操作查询十五条直接调用的私有静态执行包络；不读取操作业务总价。
use cosmos_index::{U64SchemaSupportCosts, U8BitmapCheckSupportCosts};
use super::{frames as h, arithmetic::{sum, maximum}};

/// 返回本图操作查询执行的受控源码控制对象字节包络，限本图组件消费。
///
/// 必须 const/inline const 消费；完整 Schema/bitmap 和每个 G/P/C/R 来源全部必需。
/// 未知/尺寸不可表示/受检溢出返回 None；不授予构建、检查或资源准入能力。
/// 固定闭包时间/额外空间 O(1)，无分配、借用或共享写；运行期消费者父、机器栈和平台内部成本另计。
pub(in crate::renumbered_graph) const fn preflight_control_cost() -> Option<u64> {
    from_sources(
        cosmos_index::u64_schema_support_costs::<cosmos_graph_schema::VertexKind, cosmos_graph_schema::EdgeKind>(),
        cosmos_index::u8_bitmap_check_support_costs(),
        cosmos_graph_schema::directed_renumbered_graph_preflight_control_cost(),
        cosmos_graph_producer::directed_renumbered_graph_query_planning_control_cost(),
        cosmos_graph_checker::directed_renumbered_graph_query_planning_control_cost(),
        cosmos_runtime::resource_entry_static_control_cost::<u64>(),
        cosmos_runtime::resource_entry_static_control_cost::<u8>(),
    )
}

/// 正常出口的完整来源接缝；两记录成功后才读取 QB64/QB8，不复制低层费用公式。
const fn from_sources(schema: Option<U64SchemaSupportCosts>, bitmap: Option<U8BitmapCheckSupportCosts>, g: Option<u64>, p: Option<u64>, c: Option<u64>, r64: Option<u64>, r8: Option<u64>) -> Option<u64> {
    let schema = match schema { Some(schema) => schema, None => return None };
    let bitmap = match bitmap { Some(bitmap) => bitmap, None => return None };
    chain(h::query(), &direct_calls(&schema, &bitmap, g, p, c, r64, r8))
}

/// 与真实 query.rs 十五条运行期调用同序：Schema、Checker、Result、五 Producer、09B、两排列、两资源、两缓冲。
/// 同一包络重复用于各具名调用边，顺序执行的峰值不按调用次数相加。
const fn direct_calls(s: &U64SchemaSupportCosts, b: &U8BitmapCheckSupportCosts, g: Option<u64>, p: Option<u64>, c: Option<u64>, r64: Option<u64>, r8: Option<u64>) -> [Option<u64>; 15] {
    [g, c, c, p, p, p, p, p, c, g, g, r64, r8, Some(s.two_buffer_cost_query), Some(b.two_buffer_cost_query)]
}

/// 完整 H 加全部必需子峰值；N 项 O(N)/O(1)，非主导 None 与受检溢出均拒绝。
const fn chain(parent: Option<u64>, children: &[Option<u64>]) -> Option<u64> {
    sum(&[(1, parent), (1, maximum(children))])
}

#[cfg(test)]
#[path = "preflight_contract.rs"]
mod contract;
