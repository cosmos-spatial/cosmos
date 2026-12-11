use super::{Disk, DiskContactCost, DiskContacts, check, count, order::Orders, result};
use crate::error::{cancel_at, capacity_error, observe, observe_at};
use crate::region_boolean::WORKING_SET_LIMIT;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_memory::SharedControlLayout;
use cosmos_runtime::{BudgetedScratch, PreparedResult, ResourceLedger, resource_entry_control_cost, shared_result_control_cost};
use core::mem::{size_of, size_of_val};

const CONTACT_BYTES: u64 = 2 * size_of::<u64>() as u64;

/// @brief 从一个原始只读切片独立检查并发布完整关系。
/// @pre `outer` 为公共入口仍活跃的控制对象字节；已准入的 P0 圆心不会再次转换。
/// @post 候选、检查和发布绑定同一冻结载荷。调用一账，所有暂存先于最后取消检查释放。
pub fn publish_disk_contacts(input: &[Disk], cancel: CancellationToken<'_>, outer: u64) -> Result<DiskContacts> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    u32::try_from(input.len()).map_err(|_| capacity_error())?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let borrowed = u64::try_from(size_of_val(input)).map_err(|_| capacity_error())?;
    let ledger = ResourceLedger::new(borrowed, control(outer)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    run(input, &ledger, cancel, || {})
}

fn run(input: &[Disk], ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce()) -> Result<DiskContacts> {
    let outcome = prepare(input, ledger, cancel).and_then(|(prepared, cost)| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = prepared.finish_for_return().map_err(|(error, _)| error)?;
        Ok(DiskContacts { words, cost })
    });
    if outcome.is_err() { ledger.seal()?; }
    outcome
}

fn prepare<'l>(input: &[Disk], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<(PreparedResult<'l, u64>, DiskContactCost)> {
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    observe(cancel).map_err(construct)?;
    let mut nonempty = 0;
    for disk in input {
        observe(cancel).map_err(construct)?;
        nonempty += usize::from(disk.diameter_nm != 0);
    }
    let mut orders = Orders::build(input, nonempty, ledger, cancel).map_err(construct)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let max_hits = hit_limit(ledger)?;
    let mut expected = count::expected(input, &orders, ledger, cancel).map_err(validate)?;
    let (boxes, hits) = check::real_count(input, &mut orders, expected.as_mut_slice(), max_hits, cancel).map_err(validate)?;
    drop(expected);

    observe(cancel).map_err(construct)?;
    let frozen = result::build(input, &mut orders, hits, ledger, cancel).map_err(construct)?;
    drop(orders);
    check::frozen(input, frozen.as_slice(), hits, cancel).map_err(validate)?;
    let prepared = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    let snapshot = ledger.snapshot();
    let cost = DiskContactCost {
        closed_box_pairs: u64::try_from(boxes).map_err(|_| capacity_error())?,
        borrowed_bytes: snapshot.borrowed,
        peak_controlled_bytes: snapshot.high_water,
        result_allocation_bytes: prepared.allocation_bytes(),
    };
    Ok((prepared, cost))
}

/// 写入时端点工作集仍在，附接共享控制块时只剩固定控制和载荷。取两段实际较紧的费用。
fn hit_limit(ledger: &ResourceLedger) -> Result<u64> {
    let cost = ledger.snapshot();
    let control = SharedControlLayout::<u64>::for_type()?.allocation_bytes();
    let free = cost.reserved - cost.borrowed;
    let Some(final_available) = (free - cost.exit).checked_sub(control) else {
        return Err(Error::new(ErrorCode::BudgetExceeded));
    };
    Ok((free - cost.used).min(final_available) / CONTACT_BYTES)
}

fn control(outer: u64) -> Result<u64> {
    // 计入固定入口/共享提交链及本路径存活的排序、精确比较、账目与暂存控制。
    let local = size_of::<(
        [Result<Orders<'_>>; 3], [Orders<'_>; 2], [BudgetedScratch<'_, usize>; 8],
        [BudgetedScratch<'_, [u64; 2]>; 3], [Result<DiskContacts>; 4], [PreparedResult<'_, u64>; 3],
        [&[Disk]; 12], [CancellationToken<'_>; 12], [Disk; 16], [usize; 128], [i128; 32], [Error; 12],
    )>();
    [outer, u64::try_from(local).map_err(|_| capacity_error())?, resource_entry_control_cost::<u64>()?,
        shared_result_control_cost::<u64>()?]
        .into_iter().try_fold(0, |a, b| u64::checked_add(a, b).ok_or_else(capacity_error))
}

#[cfg(test)]
mod tests;
