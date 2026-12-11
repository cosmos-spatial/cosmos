use cosmos_index::{U8BitmapCheckSupportCosts, U64SchemaSupportCosts, u8_bitmap_check_support_costs, u64_schema_support_costs};
use cosmos_memory::shared_query_planning_control_cost;
use super::{arithmetic::maximum, owner_frames};

/// 解包全部六字段位图、两字段 scalar/query 及共享读取查询执行支持。
/// O(1) const 组合；包括非主导未知均拒绝，不复制旧私有公式或权限。
pub(super) const fn compute(bitmap: Option<U8BitmapCheckSupportCosts>, schema: Option<U64SchemaSupportCosts>,
    planning: Option<u64>, pointer: Option<u64>,
) -> Option<u64> {
    let bitmap = match bitmap { Some(value) => value, None => return None };
    let schema = match schema { Some(value) => value, None => return None };
    maximum(&[Some(bitmap.bytes),Some(bitmap.prepare),Some(bitmap.reset),Some(bitmap.mark),
        Some(bitmap.layout),Some(bitmap.two_buffer_cost_query),Some(schema.scalar),
        Some(schema.two_buffer_cost_query),planning,pointer])
}
pub(super) const fn quote<K>() -> Option<u64> {
    compute(u8_bitmap_check_support_costs(),u64_schema_support_costs::<K,K>(),
        shared_query_planning_control_cost(),owner_frames::pointer::<K>())
}
