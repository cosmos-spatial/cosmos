//! 既有 u64 Loan 单式的四字段写支持投影登记。

mod record;
mod query;
#[cfg(test)]
mod contract;

pub use record::U64LoanWriteSupportCosts;
pub use query::u64_loan_write_support_costs;
