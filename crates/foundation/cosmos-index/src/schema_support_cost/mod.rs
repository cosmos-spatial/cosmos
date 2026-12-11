//! 具名u64 schema低层成本投影的登记及受控导出。

mod record;
mod inputs;
mod aggregate;
mod query;
#[cfg(test)]
pub(crate) mod contract;

pub use record::U64SchemaSupportCosts;
pub use query::u64_schema_support_costs;
