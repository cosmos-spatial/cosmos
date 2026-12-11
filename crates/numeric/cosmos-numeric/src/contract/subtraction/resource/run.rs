//! 真正拥有单输出的 helper，全部失败在 owner 作用域内退出。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferLayout, Building};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};
use crate::{NaturalRef, NaturalCapacity, sub_natural, compare_natural};

/// 完整初始化后才借可写切片；仅减法 Ok 才比较，Err 不重解释半成品。
/// 三个输入只读有效且输出独占，容量/layout由同一规划传入。初始化长度
/// 始终为完整 target，数学有效长度另由减法决定，整个 owner 容量持续计费。
/// 所有出口结束视图/Loan再析构 owner，既有字段顺序先归还存储再退账，
/// 故正常退出为 Open/U=E/P0，调用方才 seal。无 forget、第二块或提前 seal。
/// n 为完整输出容量，时间 O(n)、真实空间 O(n)、控制 O(1)，无借用逃逸；
/// 清理不取消、不申请，实际申请失败与预算拒绝保持原错误。
pub(super) fn run_owned(ledger: &ResourceLedger, left: &NaturalRef<'_>, right: &NaturalRef<'_>, expected: &NaturalRef<'_>, capacity: &NaturalCapacity, layout: BufferLayout<u32>, cancel: CancellationToken<'_>) -> Result<Ordering> {
    let allocated = BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout);
    let mut owner = match allocated { Ok(owner) => owner, Err(error) => return Err(error) };
    let owner_ref = &mut owner;
    let mut loan = owner_ref.loan();
    let target = capacity.limb_capacity();
    let fill_loan = &mut loan;
    let filled = fill_loan.fill_to(target,0,cancel);
    match filled { Ok(()) => (), Err(error) => return Err(error) }
    let read_loan = &loan;
    let filled_len = read_loan.len();
    let inconsistent = filled_len != target;
    if inconsistent { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let write_loan = &mut loan;
    let output = write_loan.as_mut_slice();
    let subtracted = sub_natural(left,right,output,capacity,cancel);
    let difference = match subtracted { Ok(difference) => difference, Err(error) => return Err(error) };
    let difference_ref = &difference;
    let compared = compare_natural(difference_ref,expected,cancel);
    compared
}
