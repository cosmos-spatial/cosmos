//! 临时G/XYZ真实owner作用域，返回只借外部Qn/Qd。
use super::split::split_rational_workspace;
use crate::{IntegerRef, NaturalCapacity, RationalRef, normalize_rational};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferLayout, Building};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};
/// 临时块完整MAX初始化、受检四分，退出结束Loan后真实释放再退账。
/// 完整Result原样返回，无scratch寿命逃逸或半值；O(K³+target)，无清理分配和共享写。
pub(super) fn run_workspace<'n, 'd>(
    ledger: &ResourceLedger,
    numerator: &IntegerRef<'_>,
    denominator: &IntegerRef<'_>,
    qn: &'n mut [u32],
    qd: &'d mut [u32],
    qn_capacity: &NaturalCapacity,
    qd_capacity: &NaturalCapacity,
    g_capacity: &NaturalCapacity,
    scratch_capacity: &NaturalCapacity,
    scratch_layout: BufferLayout<u32>,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'n, 'd>> {
    let allocated = BudgetedBuffer::<u32, Building>::try_allocate(ledger, scratch_layout);
    let mut owner = match allocated {
        Ok(owner) => owner,
        Err(error) => return Err(error),
    };
    let owner_ref = &mut owner;
    let mut loan = owner_ref.loan();
    let layout_ref = &scratch_layout;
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
    let partitioned = split_rational_workspace(partition_view, g_capacity, scratch_capacity);
    let parts = match partitioned {
        Ok(parts) => parts,
        Err(error) => return Err(error),
    };
    let (g, x, y, z) = parts;
    let work_g = &mut *g;
    let work_x = &mut *x;
    let work_y = &mut *y;
    let work_z = &mut *z;
    let normalized = normalize_rational(
        numerator,
        denominator,
        qn,
        qd,
        work_g,
        work_x,
        work_y,
        work_z,
        qn_capacity,
        qd_capacity,
        g_capacity,
        scratch_capacity,
        cancel,
    );
    normalized
}
