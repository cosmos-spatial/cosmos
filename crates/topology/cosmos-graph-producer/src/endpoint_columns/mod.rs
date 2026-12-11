//! 新边序端点生成；临时目标域不被冒充最终 Source 身份。
mod build;
mod step;
mod item;
mod cost;
pub use build::build_directed_renumbered_endpoints;
pub use cost::directed_renumbered_endpoints_producer_control_cost;
#[cfg(test)] mod behavior_contract;
#[cfg(test)] mod step_contract;

pub(crate) use cost::query_frame;
