#![no_std]
#![forbid(unsafe_code)]

//! COSMOS 底层共享值与受检非负整数能力。

pub mod checked;
mod cancellation;
mod error;
mod error_code;
mod error_stage;
mod result;
mod storage_extent;
mod control_cost;

pub use error::Error;
pub use cancellation::{CancellationState, CancellationToken};
pub use error_code::ErrorCode;
pub use error_stage::ErrorStage;
pub use result::Result;
pub use storage_extent::{StorageExtent, checked_storage_extent};
pub use control_cost::{error_new_control_cost, cancellation_token_control_cost,
    cancellation_token_creation_control_cost,
    checked_usize_to_u64_control_cost, checked_u64_to_usize_control_cost,
    native_u64_checked_binary_control_cost, checked_u64_binary_control_cost,
    checked_ceil_div_control_cost};
