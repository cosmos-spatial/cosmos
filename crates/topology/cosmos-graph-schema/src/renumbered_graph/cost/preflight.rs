//! 本图账前布局和查询执行的有限静态包络；原 H 单源，完整支持先成功。
use cosmos_index::U64SchemaSupportCosts;
use super::{frames as h, arithmetic::{sum, maximum}};

/// 返回本图布局、allocation_layout 和六查询的受控源码控制对象字节上界。
///
/// 必须在 const/inline const 消费；任一完整 Schema 支持、尺寸或受检组合失败返回 None。
/// 不以旧业务报价成功为前件，不构造图、资源或资格；消费者运行期父另计。
/// 固定调用闭包时间/额外空间 O(1)，无分配、输入借用、共享状态或并发写；
/// 不包含机器栈、ABI/spill、平台内部成本，数值是有限保守包络而非逐查询最紧值。
pub const fn directed_renumbered_graph_preflight_control_cost() -> Option<u64> {
    from_schema(cosmos_index::u64_schema_support_costs::<crate::VertexKind, crate::EdgeKind>())
}

/// 正常出口的完整来源接缝；记录形成成功后才读取所需字段，不复制形成器。
const fn from_schema(source: Option<U64SchemaSupportCosts>) -> Option<u64> {
    match source { Some(source) => quote(nodes(&source)), None => None }
}

/// 槽序固定为 scalar、Qlayout、Qalloc、J06A、JV、JE、JO、JR、JG。
/// 仅 const 求值，完整参数/局部/返回 H 仍来自原所属组件，不计辅助表运行期费用。
const fn nodes(s: &U64SchemaSupportCosts) -> [Option<u64>; 9] {
    let scalar = Some(s.scalar);
    let add = chain(crate::cost::add64_frame(), &[scalar]);
    let to_usize = chain(crate::cost::to_usize_frame(), &[scalar]);
    let read = chain(crate::cost::read64_frame(), &[scalar]);
    let write = chain(h::write_boundary(), &[super::support::usize_get_mut(), scalar]);
    let layout = chain(h::layout(), &[add, to_usize, read, write, Some(s.layout), scalar]);
    let allocation = h::allocation();
    // Index permutation/relation 薄查询与 06A 同具 Option、u64、Result、Error 四槽及唯一 Error 子调用。
    let j06a = chain(crate::cost::query_frame(), &[scalar]);
    let vertex = chain(crate::vertex_property::query_frame(), &[j06a, scalar]);
    let edge = chain(crate::edge_property::query_frame(), &[j06a, scalar]);
    let origins = chain(crate::origins::query_frame(), &[j06a, j06a, scalar]);
    let reference = chain(crate::reference_property::query_frame(), &[j06a, scalar]);
    let graph = chain(h::query(), &[j06a, vertex, edge, origins, reference, scalar]);
    [scalar, layout, allocation, j06a, vertex, edge, origins, reference, graph]
}

/// 所有九槽均必需，非主导 None 仍拒绝；同一边界用于正常出口与迁移的门槛夹具。
const fn quote(terms: [Option<u64>; 9]) -> Option<u64> { maximum(&terms) }

/// 完整 H 加所有必需子峰值；N 项时间 O(N)、空间 O(1)，未知/受检溢出均拒绝。
const fn chain(parent: Option<u64>, children: &[Option<u64>]) -> Option<u64> {
    sum(&[(1, parent), (1, maximum(children))])
}

#[cfg(test)]
#[path = "preflight_contract.rs"]
mod contract;
#[cfg(test)]
#[path = "contract/preflight_gate.rs"]
mod gate_contract;
