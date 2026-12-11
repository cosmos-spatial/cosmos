use cosmos_index::U64SchemaSupportCosts;
use super::arithmetic::maximum;

/// 只投影已批准的 scalar/domain/owner查询，再加共享查询执行与本 Source ptr.eq。
/// 这些为串行子链，任何未知都不允许按零或非主导项忽略；const O(1)。
pub(super) const fn compute(schema: Option<U64SchemaSupportCosts>, query: Option<u64>, pointer: Option<u64>) -> Option<u64> {
    let schema = match schema { Some(schema) => schema, None => return None };
    maximum(&[Some(schema.scalar),Some(schema.domain),Some(schema.two_buffer_cost_query),query,pointer])
}
