//! 输出双商同owner；临时块真实释放后再核账并读取完整规范值。
use super::{split::split_rational_outputs, workspace::run_workspace};
use crate::{IntegerRef, NaturalCapacity, NaturalRef, compare_integer, compare_natural};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result, checked::checked_add};
use cosmos_memory::{BufferLayout, Building};
use cosmos_runtime::{BudgetedBuffer, LedgerState, ResourceLedger};
use core::cmp::Ordering;
/// 两布局同源且期望与输入实际不交；输出完整初始化，二分后调用真实规范化。
/// scratch已归还时核Open/P0/U=E+Dout，再读取两商并比较独立期望；最终结束输出Loan、释放退账。
/// O(K³+target)时间、O(target)存储、控制O(1)，无清理分配或共享可写状态。
pub(super) fn run_owned(
    ledger: &ResourceLedger,
    numerator: &IntegerRef<'_>,
    denominator: &IntegerRef<'_>,
    expected_numerator: &IntegerRef<'_>,
    expected_denominator: &NaturalRef<'_>,
    qn_capacity: &NaturalCapacity,
    qd_capacity: &NaturalCapacity,
    g_capacity: &NaturalCapacity,
    scratch_capacity: &NaturalCapacity,
    out_layout: BufferLayout<u32>,
    scratch_layout: BufferLayout<u32>,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let allocated = BudgetedBuffer::<u32, Building>::try_allocate(ledger, out_layout);
    let mut owner = match allocated {
        Ok(owner) => owner,
        Err(error) => return Err(error),
    };
    let owner_ref = &mut owner;
    let mut loan = owner_ref.loan();
    let layout_ref = &out_layout;
    let target = layout_ref.capacity();
    let fill_loan = &mut loan;
    let filled = fill_loan.fill_to(target, u32::MAX, cancel);
    match filled {
        Ok(()) => (),
        Err(error) => return Err(error),
    }
    let read_loan = &loan;
    let filled_len = read_loan.len();
    let inconsistent = filled_len != target;
    if inconsistent {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let write_loan = &mut loan;
    let output = write_loan.as_mut_slice();
    let partition_view = &mut *output;
    let partitioned = split_rational_outputs(partition_view, qn_capacity, qd_capacity);
    let parts = match partitioned {
        Ok(parts) => parts,
        Err(error) => return Err(error),
    };
    let (qn, qd) = parts;
    let work_qn = &mut *qn;
    let work_qd = &mut *qd;
    let calculated = run_workspace(
        ledger,
        numerator,
        denominator,
        work_qn,
        work_qd,
        qn_capacity,
        qd_capacity,
        g_capacity,
        scratch_capacity,
        scratch_layout,
        cancel,
    );
    let rational_value = match calculated {
        Ok(rational_value) => rational_value,
        Err(error) => return Err(error),
    };
    let rational_ref = &rational_value;
    let after_scratch = ledger.snapshot();
    let out_bytes = out_layout.allocation_bytes();
    let expected_used = checked_add(after_scratch.exit, out_bytes);
    let retained_used = match expected_used {
        Some(retained_used) => retained_used,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    let bad_used = after_scratch.used != retained_used;
    let bad_pending = after_scratch.pending != 0;
    let bad_state = match after_scratch.state {
        LedgerState::Open => false,
        LedgerState::Sealed | LedgerState::ClosedWithResult => true,
    };
    if bad_used || bad_pending || bad_state {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let actual_numerator = rational_ref.numerator();
    let actual_denominator = rational_ref.denominator();
    let n_compared = compare_integer(actual_numerator, expected_numerator, cancel);
    let n_order = match n_compared {
        Ok(n_order) => n_order,
        Err(error) => return Err(error),
    };
    let d_compared = compare_natural(actual_denominator, expected_denominator, cancel);
    let d_order = match d_compared {
        Ok(d_order) => d_order,
        Err(error) => return Err(error),
    };
    let chosen = match n_order {
        Ordering::Less => Ordering::Less,
        Ordering::Greater => Ordering::Greater,
        Ordering::Equal => d_order,
    };
    Ok(chosen)
}
