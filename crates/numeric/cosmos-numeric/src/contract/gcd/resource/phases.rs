//! 六阶段登记；每文件包含本阶段完整外层和业务父。
mod fill_g;mod fill_scratch;mod initial_copy;mod rotation;mod final_copy;mod finish;
pub(super) use fill_g::fill_g_round_trip;
pub(super) use fill_scratch::fill_scratch_round_trip;
pub(super) use initial_copy::initial_copy_round_trip;
pub(super) use rotation::rotation_round_trip;
pub(super) use final_copy::final_copy_round_trip;
pub(super) use finish::finish_round_trip;
