//! 本图独立 Checker 七查询的静态执行闭包；不依赖 Producer 或原业务报价成功。
use cosmos_index::U64SchemaSupportCosts;
use super::{frames_publish as h, arithmetic::{sum, maximum}};

/// 返回七项实际 Checker/Result 查询及 06C combine 的受控控制对象字节包络。
///
/// 必须 const/inline const 消费；完整来源、尺寸、加乘失败返回 None。
/// 不检查/签发/发布结果，不读取原业务 parent/support 总价；消费者运行期父另计。
/// 固定闭包时间/额外空间 O(1)，无分配或共享状态；不包括输入借用、机器栈及平台内部成本。
pub const fn directed_renumbered_graph_query_planning_control_cost() -> Option<u64> {
    from_sources(
        cosmos_index::u64_schema_support_costs::<cosmos_graph_schema::VertexKind, cosmos_graph_schema::EdgeKind>(),
        cosmos_graph_schema::directed_renumbered_graph_preflight_control_cost(),
        cosmos_memory::shared_query_planning_control_cost(),
        cosmos_runtime::resource_entry_static_control_cost::<u64>(),
        cosmos_runtime::resource_entry_static_control_cost::<u8>(),
    )
}

/// 正常出口的完整来源接缝；完整 Schema 形成后才投影 QB64，QD 使用同一真实字段。
const fn from_sources(schema: Option<U64SchemaSupportCosts>, g: Option<u64>, qm: Option<u64>, r64: Option<u64>, r8: Option<u64>) -> Option<u64> {
    let schema = match schema { Some(schema) => schema, None => return None };
    maximum(&nodes(&schema, g, qm, r64, r8))
}

/// 槽序为 J06C、JC09B、JC09C、JC09D、JC09E、JGC、JGR；Checker 无运行期 QB8。
const fn nodes(s: &U64SchemaSupportCosts, g: Option<u64>, qm: Option<u64>, r64: Option<u64>, r8: Option<u64>) -> [Option<u64>; 7] {
    let combine = chain(crate::cost::combine_frame(), &[Some(s.scalar)]);
    let j06c = chain(crate::cost::query_frame(), &[g, qm, Some(s.two_buffer_cost_query), combine, Some(s.scalar)]);
    let endpoint = chain(crate::endpoint_renumbering::query_frame(), &[g]);
    let columns = chain(crate::u64_columns::query_frame(), &[endpoint, g]);
    let origins = chain(crate::origins::query_frame(), &[g, endpoint]);
    let references = chain(crate::reference_columns::query_frame(), &[endpoint, g]);
    let check = chain(h::query(), &[g, columns, origins, references, j06c, r64, r8]);
    let qd = cosmos_runtime::shared_result_query_planning_control_cost(Some(s.two_buffer_cost_query));
    let result = chain(h::query(), &[g, qd]);
    [j06c, endpoint, columns, origins, references, check, result]
}

/// 完整 H 加所有必需子峰值；N 项 O(N)/O(1)，None（含非主导）及受检溢出均拒绝。
const fn chain(parent: Option<u64>, children: &[Option<u64>]) -> Option<u64> {
    sum(&[(1, parent), (1, maximum(children))])
}

#[cfg(test)]
#[path = "preflight_contract.rs"]
mod contract;
