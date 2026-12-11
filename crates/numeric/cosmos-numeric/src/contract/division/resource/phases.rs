//! 七个真实阶段分别登记，无公共准备状态或恢复协议。
mod outer;
mod fill;
mod clear;
mod shift;
mod compare;
mod sub;
mod commit;
mod finish;
pub(super) use outer::{fill_round_trip,clear_round_trip,shift_round_trip,compare_round_trip,sub_round_trip,commit_round_trip,finish_round_trip};
