//! 共享结果业务费用查询自身的具名const执行报价，不建立通用费用服务。

mod inputs;
mod aggregate;
mod query;
#[cfg(test)]
mod contract;

pub use query::shared_result_query_planning_control_cost;
