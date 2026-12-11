use cosmos_index::{U64SchemaSupportCosts, u64_schema_support_costs};
use cosmos_memory::shared_query_planning_control_cost;
use super::arithmetic::maximum;

/// scalar与M64查询执行投影均须存在；不以较大数值猜测替代实际支持链。
pub(super) const fn compute(schema: Option<U64SchemaSupportCosts>, memory: Option<u64>) -> Option<u64> {
    let schema = match schema { Some(schema) => schema, None => return None };
    maximum(&[Some(schema.scalar), memory])
}
pub(super) const fn quote<K>() -> Option<u64> {
    compute(u64_schema_support_costs::<K,K>(), shared_query_planning_control_cost())
}
