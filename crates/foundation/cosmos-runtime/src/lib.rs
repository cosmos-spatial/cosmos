#![no_std]
#![forbid(unsafe_code)]

//! 调用内唯一账目、一次费用责任及固定System拥有存储组合。

mod budgeted;
mod ledger;
mod ledger_snapshot;
mod ledger_state;

pub use ledger::{LiveCharge, PendingCharge, ResourceLedger};
pub use ledger::{resource_entry_control_cost, resource_entry_static_control_cost, preparation_extension_control_cost};
pub use ledger_snapshot::LedgerSnapshot;
pub use ledger_state::LedgerState;
pub use budgeted::{BudgetedBuffer, PreparedResult, two_buffer_control_cost, compact_control_cost, shared_result_control_cost, shared_result_query_planning_control_cost};
pub use budgeted::{four_shared_results_control_cost, three_shared_results_control_cost, two_shared_results_control_cost};
pub use budgeted::BudgetedScratch;
