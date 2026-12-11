use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_usize_to_u64};
use cosmos_memory::{BufferElement, BufferLayout, Building, Frozen, LoanBuffer, OwnedBuffer, owned_allocation_control_size};
use crate::{LedgerSnapshot, LiveCharge, PendingCharge, ResourceLedger};
use super::{BudgetedBuffer, PendingGuard, ReleaseAfterOwner};

fn capacity_error() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
fn size<T>() -> Result<u64> { checked_usize_to_u64(size_of::<T>()).ok_or_else(capacity_error) }
fn add(left: u64, right: u64) -> Result<u64> { checked_add(left, right).ok_or_else(capacity_error) }
fn times(value: u64, count: u64) -> Result<u64> { checked_mul(value, count).ok_or_else(capacity_error) }

/// 为本项具名消费者计算受检固定控制覆盖E_min；只适用最多两个owner、
/// 一个loan和一次申请/冻结转换，入口从两个已受检Layout开始。
///
/// 使用实际size_of及完整Option/Result布局，逐项复现任务包§5公式。
/// 全部转换/和/常数乘积受检；溢出返回表示容量错误，O(1)，无申请/回调。
/// 规划查询本身及Layout形成须在消费者前单独核控制/栈路径；返回值不包含
/// 编译器完整栈帧/spill/平台内部费用，不签发准入。seal后仍须保留E覆盖。
pub fn two_buffer_control_cost<T: BufferElement>() -> Result<u64> {
    let d = size::<ResourceLedger>()?;
    let j = size::<LedgerSnapshot>()?;
    let x = size::<BufferLayout<T>>()?;
    let o = size::<OwnedBuffer<T, Building>>()?.max(size::<OwnedBuffer<T, Frozen>>()?);
    let w = size::<BudgetedBuffer<'_, T, Building>>()?.max(size::<BudgetedBuffer<'_, T, Frozen>>()?);
    let l = size::<LoanBuffer<'_, T>>()?;
    let v = size::<LiveCharge<'_>>()?;
    let g = size::<PendingGuard<'_>>()?;
    let r = size::<ReleaseAfterOwner<'_>>()?;
    let a = checked_usize_to_u64(owned_allocation_control_size::<T>()).ok_or_else(capacity_error)?;
    let z = size::<Error>()?;
    let integers = times(size::<u64>()?, 4)?;
    let indices = times(size::<usize>()?, 2)?;
    let entry = add(add(add(d, times(x, 2)?)?, size::<CancellationToken<'_>>()?)?, add(times(z, 2)?, integers)?)?;

    let mut allocate = add(times(x, 2)?, size::<Result<PendingCharge<'_>>>()?)?;
    allocate = add(allocate, add(g, a)?)?;
    allocate = add(allocate, add(o, size::<Result<OwnedBuffer<T, Building>>>()?)?)?;
    allocate = add(allocate, add(add(v, r)?, size::<Result<BudgetedBuffer<'_, T, Building>>>()?)?)?;
    allocate = add(allocate, add(times(d, 2)?, j)?)?;
    allocate = add(allocate, add(add(times(z, 2)?, integers)?, indices)?)?;

    let mut freeze = add(o, r)?;
    freeze = add(freeze, size::<core::result::Result<OwnedBuffer<T, Frozen>, (Error, OwnedBuffer<T, Building>)>>()?)?;
    freeze = add(freeze, size::<core::result::Result<BudgetedBuffer<'_, T, Frozen>, (Error, BudgetedBuffer<'_, T, Building>)>>()?)?;
    freeze = add(freeze, add(times(z, 2)?, indices)?)?;

    let release = add(add(add(a, x)?, add(v, size::<Option<LiveCharge<'_>>>()?)?)?, add(times(d, 2)?, j)?)?;
    add(add(add(entry, times(w, 2)?)?, l)?, allocate.max(freeze).max(release))
}

#[cfg(test)]
pub(super) fn checked_cost_overflow() {
    assert_eq!(add(u64::MAX, 1).unwrap_err().code, ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(times(u64::MAX, 2).unwrap_err().code, ErrorCode::RepresentationCapacityExceeded);
}
