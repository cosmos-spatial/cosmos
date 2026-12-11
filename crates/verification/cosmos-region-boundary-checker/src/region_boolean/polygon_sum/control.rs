use super::{Vertex, adapt, blocks::Blocks, draft::Draft};
use crate::{error::capacity_error, publication::PreparedRegion, region_boolean::raw};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_runtime::BudgetedScratch;
use cosmos_triangulation_checker::{CdtInput, accounted_cdt_control};
use core::mem::size_of;

mod borrowing;
pub(super) use borrowing::borrowed;

pub(super) fn shape_mismatch() -> Error {
    Error {
        code: ErrorCode::ContractMismatch,
        stage: Some(ErrorStage::InputValidation),
        input_index: None,
    }
}

/// 原料阶段内的共用几何检查仍在认定公开输入资格。只定位本次受理的取消。
pub(super) fn input_cancel(mut error: Error) -> Error {
    if error.code == ErrorCode::Cancelled {
        error.stage = Some(ErrorStage::InputValidation);
    }
    error
}

pub(super) fn fixed(outer: u64) -> Result<u64> {
    let local = size_of::<(
        [Blocks<'_>; 5],
        [Draft<'_>; 4],
        [Option<CdtInput<'_>>; 9],
        [Vertex; 35],
        [usize; 60],
        [Result<PreparedRegion<'_>>; 5],
        [BudgetedScratch<'_, usize>; 20],
        [CancellationToken<'_>; 14],
    )>() as u64;
    [
        raw::geometry_control_bytes()?,
        raw::filling_control_bytes(),
        accounted_cdt_control()?,
        adapt::control_bytes(),
        crate::publication::convex_sum::control_bytes(),
        crate::publication::empty_region_control_bytes()?,
        local,
        outer,
    ]
    .into_iter()
    .try_fold(0u64, |a, b| a.checked_add(b).ok_or_else(capacity_error))
}
