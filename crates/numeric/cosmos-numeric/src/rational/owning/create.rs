//! 固定 i128 域的普通创建、受控工作集与唯一失败终止边界。
mod api;
mod run;
mod input;
mod preflight;
mod resources;
mod types;
mod facts;
mod transfer;
mod termination;
mod cost;
#[cfg(test)]
mod observation;
#[cfg(test)]
mod contract;
pub use api::{create_rational_from_i128, create_rational_from_i128_with_cancellation};
