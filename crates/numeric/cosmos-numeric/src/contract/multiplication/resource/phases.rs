//! 真实阶段只登记具名父与受控出口。
mod outer;
mod fill;
mod clear;
mod step;
mod finish;
pub(super) use outer::{fill_round_trip,clear_round_trip,step_round_trip,finish_round_trip};
