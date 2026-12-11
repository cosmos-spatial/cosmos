//! 八个真实取消阶段，仅登记与受控导出。
mod outer;
mod fill;
mod clear;
mod threshold;
mod shift2;
mod compare;
mod sub;
mod root_shift;
mod finish;
pub(super) use outer::{fill_round_trip,clear_round_trip,threshold_round_trip,shift2_round_trip,compare_round_trip,sub_round_trip,root_shift_round_trip,finish_round_trip};
