//! 固定System共享控制与封存载荷；不借账目，不签发独立检查结论。

mod inner;
mod layout;
mod prepared;
mod buffer;
mod count;
mod release;
mod query_planning_cost;

pub use layout::{SharedControlLayout, shared_attach_control_cost, shared_query_control_cost};
pub use prepared::{PreparedControl, UniqueShared};
pub use buffer::SharedBuffer;
pub use query_planning_cost::{shared_query_planning_control_cost, shared_attach_query_planning_control_cost, shared_control_layout_control_cost};

#[cfg(test)]
#[path = "contract.rs"]
mod contract;
#[cfg(test)]
mod query_contract;
#[cfg(test)]
mod layout_contract;
