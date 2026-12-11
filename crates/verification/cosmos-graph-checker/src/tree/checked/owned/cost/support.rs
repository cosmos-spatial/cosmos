//! 真实旧查询执行支持；完整成功记录及每个必需Option均严格消费。
use cosmos_index::{U64SchemaSupportCosts,u64_schema_support_costs};
use cosmos_memory::{shared_query_planning_control_cost,shared_control_layout_control_cost};
use cosmos_runtime::shared_result_query_planning_control_cost;
use super::{arithmetic::maximum,read_frames};
pub(super) const fn scalar<K>()->Option<u64>{match u64_schema_support_costs::<K,K>(){Some(value)=>Some(value.scalar),None=>None}}
pub(super) const fn result_inputs(schema:Option<U64SchemaSupportCosts>,planning:Option<u64>,layout:Option<u64>,pointer:Option<u64>)->Option<u64>{
    let schema=match schema{Some(value)=>value,None=>return None};
    maximum(&[Some(schema.scalar),Some(schema.two_buffer_cost_query),planning,layout,pointer])
}
pub(super) const fn result<K>()->Option<u64>{
    let schema=match u64_schema_support_costs::<K,K>(){Some(value)=>value,None=>return None};
    let planning=shared_result_query_planning_control_cost(Some(schema.two_buffer_cost_query));
    result_inputs(Some(schema),planning,shared_control_layout_control_cost::<u64>(),
        super::arithmetic::sum(&[(2,super::arithmetic::size::<*const cosmos_index::U64KeySource<'_,K>>()),(1,super::arithmetic::size::<bool>())]))
}
pub(super) const fn read_inputs(schema:Option<U64SchemaSupportCosts>,planning:Option<u64>,pointer:Option<u64>)->Option<u64>{
    let schema=match schema{Some(value)=>value,None=>return None};
    maximum(&[Some(schema.scalar),Some(schema.two_buffer_cost_query),planning,pointer])
}
pub(super) const fn read<K>()->Option<u64>{read_inputs(u64_schema_support_costs::<K,K>(),shared_query_planning_control_cost(),read_frames::pointer())}
