//! 借入计量的单源静态费用登记。
mod leaves;
mod frames;
mod query;
pub(crate) use query::{u64_slice_range_control_cost,cancellation_range_control_cost,union_two_control_cost};
pub(crate) use query::{u8_slice_range_control_cost,union_eighteen_control_cost};
#[cfg(test)]
mod contract;
#[cfg(test)]
mod graph_contract;
