//! 25父及24静态来源单源；账前E0独立于完整业务报价成功。
pub(super) mod arithmetic;
mod frames;
mod planning_frames;
mod entry_frames;
mod support;
mod query;
pub(super) use query::terminal_control_cost;
pub(super) use support::{TERMINAL_STATIC_SUPPORTED,static_parts};
#[cfg(test)] pub(super) use support::{held_values,called_values,combine};
#[cfg(test)] pub(super) use query::{test_delta,test_static_cover};
