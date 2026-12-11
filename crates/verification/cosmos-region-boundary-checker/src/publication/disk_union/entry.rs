use super::{contours, matching, sparse, super::{PreparedRegion, PublishedRegion, empty_region_control_bytes, prepare_empty_region}};
use crate::{
    Disk, error::{cancel_at, capacity_error, observe_at},
    region_boolean::{WORKING_SET_LIMIT, filling_control_bytes, geometry_control_bytes},
};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorStage, Result};
use cosmos_runtime::ResourceLedger;
use core::mem::{size_of, size_of_val};

/// @brief 从同一真实圆盘切片生成并签发完整正则并集。
/// @pre 圆心已准入 P0，直径为整纳米，上层仍活的控制字节由 `outer` 提供。
/// @post 原借用、工作区及最终区域共用一个账目。最终取消检查前释放全部暂存。
/// @complexity 以输入、实际闭盒候选、真几何事件及编号量计。全零批次只需要常数额外存储。
pub fn publish_disk_union(input: &[Disk], cancel: CancellationToken<'_>, outer: u64) -> Result<PublishedRegion> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let borrowed = (size_of_val(input) as u64).checked_add(size_of::<CancellationState>() as u64)
        .ok_or_else(capacity_error)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let ledger = ResourceLedger::new(borrowed, control(outer)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    execute(input, &ledger, cancel, || {})
}

pub(super) fn execute(
    input: &[Disk], ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<PublishedRegion> {
    let result = prepare(input, ledger, cancel).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel).map_err(cancel_at(ErrorStage::Commit))
    });
    if result.is_err() {
        ledger.seal()?;
    }
    result
}

fn prepare<'l>(input: &[Disk], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<PreparedRegion<'l>> {
    let stage = ErrorStage::CandidateConstruction;
    let mut count = 0;
    for disk in input {
        observe_at(cancel, stage)?;
        count += usize::from(disk.diameter_nm != 0);
    }
    if count == 0 {
        return prepare_empty_region(ledger, cancel).map_err(cancel_at(stage));
    }
    if let Some(matching) = matching::prove(input, count, ledger, cancel).map_err(cancel_at(stage))? {
        return sparse::prepare(input, &matching, ledger, cancel, |_| {}).map_err(cancel_at(stage));
    }
    contours::prepare(input, count, ledger, cancel).map_err(cancel_at(stage))
}

pub(super) fn control(outer: u64) -> Result<u64> {
    let entry = size_of::<([&[Disk]; 6], [CancellationToken<'_>; 8], [Result<PublishedRegion>; 5],
        [Result<PreparedRegion<'_>>; 5], [ResourceLedger; 2], [u64; 12])>() as u64;
    let general = geometry_control_bytes()?.checked_add(filling_control_bytes())
        .and_then(|n| n.checked_add(contours::control_bytes())).ok_or_else(capacity_error)?;
    [entry, outer, general.max(empty_region_control_bytes()?).max(sparse::control_bytes()?)]
        .into_iter().try_fold(0u64, |a, b| a.checked_add(b).ok_or_else(capacity_error))
}
