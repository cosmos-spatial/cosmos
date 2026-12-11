//! 一般关系控制成本的登记；生产不依赖 Runtime。

mod algorithm;
mod planning;
mod read;
mod query;
#[cfg(test)]
mod contract;

pub use query::relation_control_cost;
