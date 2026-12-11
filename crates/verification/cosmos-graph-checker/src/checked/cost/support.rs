use cosmos_index::{U64SchemaSupportCosts, u64_schema_support_costs};
use cosmos_graph_schema::{VertexKind, EdgeKind};
use cosmos_memory::shared_control_layout_control_cost;
use cosmos_runtime::shared_result_query_planning_control_cost;
use super::{arithmetic::maximum, frames};

/// Q03D 只取真实 VertexKind/EdgeKind 的 Q03B；未知原样传播，const O(1)。
pub(super) const fn compute(schema: Option<U64SchemaSupportCosts>, layout: Option<u64>, pointer: Option<u64>) -> Option<u64> {
    let schema = match schema { Some(schema) => schema, None => return None };
    maximum(&[shared_result_query_planning_control_cost(Some(schema.two_buffer_cost_query)),
        layout,Some(schema.scalar),pointer])
}
pub(super) const SUPPORT: Option<u64> = compute(u64_schema_support_costs::<VertexKind,EdgeKind>(),
    shared_control_layout_control_cost::<u64>(),frames::pointer());
