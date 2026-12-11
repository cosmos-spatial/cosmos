//! 完整外层按实际B/D/E受检；M2补第二真实Loan，不修改Runtime私有前件。
use super::super::split::{split_rational_outputs, split_rational_workspace};
use super::super::{host::Out, phase_cost};
use crate::contract::resource::finish::finish;
use crate::gcd_natural;
use crate::{
    IntegerRef, NaturalCapacity, rational_capacity::check_rational_outputs,
    rational_exact::exact_rational_quotient,
};
use crate::{
    IntegerSign, common::observe, integer_from_parts, natural_from_canonical_limbs,
    rational_normalization_capacity,
};
use cosmos_foundation::CancellationToken;
use cosmos_foundation::{
    CancellationState, Error, ErrorCode, Result,
    checked::{checked_add, checked_mul, checked_sub, checked_usize_to_u64},
};
use cosmos_memory::Building;
use cosmos_memory::{BufferLayout, LoanBuffer};
use cosmos_runtime::BudgetedBuffer;
use cosmos_runtime::{ResourceLedger, resource_entry_control_cost, two_buffer_control_cost};
use core::{cmp::Ordering, mem::size_of};
/// 实际不交输入与独立state计B，两个完整块计D；清理实际完成后唯一finish。
/// 准备错误不伪造快照，业务原错和seal优先，仅成功末观察取消；O(1)准备，业务O(K³)，无借用逃逸。
pub(in crate::contract::rational::resource) fn after_denominator_round_trip(
    n: &[u32],
    n_sign: IntegerSign,
    d: &[u32],
    d_sign: IntegerSign,
    state: &CancellationState,
    reserve_shortfall: u64,
) -> Result<Out> {
    let token = state.token();
    let observed = observe(token);
    match observed {
        Ok(()) => (),
        Err(error) => return Err(error),
    }
    let n_len = n.len();
    let d_len = d.len();
    let element_size = size_of::<u32>();
    let state_size = size_of::<CancellationState>();
    let mut checked = checked_usize_to_u64(n_len);
    let n_count = match checked {
        Some(n_count) => n_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_usize_to_u64(d_len);
    let d_count = match checked {
        Some(d_count) => d_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_usize_to_u64(element_size);
    let element_bytes = match checked {
        Some(element_bytes) => element_bytes,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_usize_to_u64(state_size);
    let state_bytes = match checked {
        Some(state_bytes) => state_bytes,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_add(n_count, d_count);
    let total_count = match checked {
        Some(total_count) => total_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_mul(total_count, element_bytes);
    let array_bytes = match checked {
        Some(array_bytes) => array_bytes,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_add(array_bytes, state_bytes);
    let borrowed = match checked {
        Some(borrowed) => borrowed,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    let n_natural = natural_from_canonical_limbs(n, token);
    let n_value = match n_natural {
        Ok(n_value) => n_value,
        Err(error) => return Err(error),
    };
    let n_constructed = integer_from_parts(n_sign, n_value, token);
    let n_integer = match n_constructed {
        Ok(n_integer) => n_integer,
        Err(error) => return Err(error),
    };
    let n_ref = &n_integer;
    let d_natural = natural_from_canonical_limbs(d, token);
    let d_value = match d_natural {
        Ok(d_value) => d_value,
        Err(error) => return Err(error),
    };
    let d_constructed = integer_from_parts(d_sign, d_value, token);
    let d_integer = match d_constructed {
        Ok(d_integer) => d_integer,
        Err(error) => return Err(error),
    };
    let d_ref = &d_integer;
    let planned = rational_normalization_capacity(n_ref, d_ref);
    let capacities = match planned {
        Ok(capacities) => capacities,
        Err(error) => return Err(error),
    };
    let (qn_capacity, qd_capacity, g_capacity, scratch_capacity) = capacities;
    let qn_capacity_ref = &qn_capacity;
    let qd_capacity_ref = &qd_capacity;
    let g_capacity_ref = &g_capacity;
    let scratch_capacity_ref = &scratch_capacity;
    let qn_slots = qn_capacity_ref.limb_capacity();
    let qd_slots = qd_capacity_ref.limb_capacity();
    let g_slots = g_capacity_ref.limb_capacity();
    let s_slots = scratch_capacity_ref.limb_capacity();
    checked = checked_usize_to_u64(qn_slots);
    let qn_count = match checked {
        Some(qn_count) => qn_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_usize_to_u64(qd_slots);
    let qd_count = match checked {
        Some(qd_count) => qd_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_usize_to_u64(g_slots);
    let g_count = match checked {
        Some(g_count) => g_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_usize_to_u64(s_slots);
    let s_count = match checked {
        Some(s_count) => s_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_add(qn_count, qd_count);
    let out_count = match checked {
        Some(out_count) => out_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_mul(s_count, 3);
    let three_s = match checked {
        Some(three_s) => three_s,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_add(g_count, three_s);
    let scratch_count = match checked {
        Some(scratch_count) => scratch_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    let out_planned = BufferLayout::<u32>::for_capacity(out_count);
    let out_layout = match out_planned {
        Ok(out_layout) => out_layout,
        Err(error) => return Err(error),
    };
    let out_layout_ref = &out_layout;
    let scratch_planned = BufferLayout::<u32>::for_capacity(scratch_count);
    let scratch_layout = match scratch_planned {
        Ok(scratch_layout) => scratch_layout,
        Err(error) => return Err(error),
    };
    let scratch_layout_ref = &scratch_layout;
    let out_bytes = out_layout_ref.allocation_bytes();
    let scratch_bytes = scratch_layout_ref.allocation_bytes();
    checked = checked_add(out_bytes, scratch_bytes);
    let total_bytes = match checked {
        Some(total_bytes) => total_bytes,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = const { phase_cost::static_control() };
    let static_control = match checked {
        Some(static_control) => static_control,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    let mut query_result = two_buffer_control_cost::<u32>();
    let e03b = match query_result {
        Ok(e03b) => e03b,
        Err(error) => return Err(error),
    };
    checked = const { crate::cost::arithmetic::size::<LoanBuffer<'_, u32>>() };
    let loan_extra = match checked {
        Some(loan_extra) => loan_extra,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_add(e03b, loan_extra);
    let e03b_two = match checked {
        Some(e03b_two) => e03b_two,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    query_result = resource_entry_control_cost::<u32>();
    let entry = match query_result {
        Ok(entry) => entry,
        Err(error) => return Err(error),
    };
    let runtime_larger = e03b_two > entry;
    let runtime_bound = if runtime_larger { e03b_two } else { entry };
    checked = checked_add(static_control, runtime_bound);
    let control = match checked {
        Some(control) => control,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_add(borrowed, control);
    let fixed = match checked {
        Some(fixed) => fixed,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_add(fixed, total_bytes);
    let limit = match checked {
        Some(limit) => limit,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_sub(limit, reserve_shortfall);
    let reserved = match checked {
        Some(reserved) => reserved,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    let created = ResourceLedger::new(borrowed, control, reserved, limit);
    let ledger = match created {
        Ok(ledger) => ledger,
        Err(error) => return Err(error),
    };
    let ledger_ref = &ledger;
    let run_result = run_after_denominator(
        ledger_ref,
        n_ref,
        d_ref,
        qn_capacity_ref,
        qd_capacity_ref,
        g_capacity_ref,
        scratch_capacity_ref,
        out_layout,
        scratch_layout,
        state,
        token,
    );
    let finished = finish(ledger_ref, run_result, token);
    Ok(finished)
}
/// 实际双owner、完整初始化及六槽；在真实子调用之间请求取消，不声称完整生产栈内注入。
/// 失败立即退出，完整清理后封账；真实Err原样保留。
/// 受测取消调用意外Ok映IIV，防止finish的末取消掩盖；O(K³+target)，无清理分配。
fn run_after_denominator(
    ledger: &ResourceLedger,
    numerator: &IntegerRef<'_>,
    denominator: &IntegerRef<'_>,
    qn_capacity: &NaturalCapacity,
    qd_capacity: &NaturalCapacity,
    g_capacity: &NaturalCapacity,
    scratch_capacity: &NaturalCapacity,
    out_layout: BufferLayout<u32>,
    scratch_layout: BufferLayout<u32>,
    state: &CancellationState,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let out_allocated = BudgetedBuffer::<u32, Building>::try_allocate(ledger, out_layout);
    let mut out_owner = match out_allocated {
        Ok(owner) => owner,
        Err(error) => return Err(error),
    };
    let out_owner_ref = &mut out_owner;
    let mut out_loan = out_owner_ref.loan();
    let out_layout_ref = &out_layout;
    let out_target = out_layout_ref.capacity();
    let out_fill_loan = &mut out_loan;
    let out_filled = out_fill_loan.fill_to(out_target, u32::MAX, cancel);
    match out_filled {
        Ok(()) => (),
        Err(error) => return Err(error),
    }
    let out_read_loan = &out_loan;
    let out_filled_len = out_read_loan.len();
    let out_inconsistent = out_filled_len != out_target;
    if out_inconsistent {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let out_write_loan = &mut out_loan;
    let out_output = out_write_loan.as_mut_slice();
    let out_partition_view = &mut *out_output;
    let out_partitioned = split_rational_outputs(out_partition_view, qn_capacity, qd_capacity);
    let out_parts = match out_partitioned {
        Ok(out_parts) => out_parts,
        Err(error) => return Err(error),
    };
    let (qn, qd) = out_parts;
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
    let observed = observe(cancel);
    match observed {
        Ok(()) => (),
        Err(error) => return Err(error),
    }
    let n_preflight: &[u32] = qn;
    let d_preflight: &[u32] = qd;
    let g_preflight: &[u32] = g;
    let x_preflight: &[u32] = x;
    let y_preflight: &[u32] = y;
    let z_preflight: &[u32] = z;
    let checked = check_rational_outputs(
        numerator,
        denominator,
        n_preflight,
        d_preflight,
        g_preflight,
        x_preflight,
        y_preflight,
        z_preflight,
        qn_capacity,
        qd_capacity,
        g_capacity,
        scratch_capacity,
    );
    match checked {
        Ok(()) => (),
        Err(error) => return Err(error),
    }
    let numerator_sign = numerator.sign();
    let denominator_sign = denominator.sign();
    let signs = (numerator_sign, denominator_sign);
    let result_sign = match signs {
        (IntegerSign::Zero, IntegerSign::Positive) | (IntegerSign::Zero, IntegerSign::Negative) => {
            IntegerSign::Zero
        }
        (IntegerSign::Positive, IntegerSign::Positive)
        | (IntegerSign::Negative, IntegerSign::Negative) => IntegerSign::Positive,
        (IntegerSign::Positive, IntegerSign::Negative)
        | (IntegerSign::Negative, IntegerSign::Positive) => IntegerSign::Negative,
        (_, IntegerSign::Zero) => return Err(Error::new(ErrorCode::InternalInvariantViolation)),
    };
    let numerator_magnitude = numerator.magnitude();
    let denominator_magnitude = denominator.magnitude();
    let work_g = &mut *g;
    let work_x = &mut *x;
    let work_y = &mut *y;
    let work_z = &mut *z;
    let computed = gcd_natural(
        numerator_magnitude,
        denominator_magnitude,
        work_g,
        work_x,
        work_y,
        work_z,
        g_capacity,
        scratch_capacity,
        cancel,
    );
    let g_value = match computed {
        Ok(g_value) => g_value,
        Err(error) => return Err(error),
    };
    let g_ref = &g_value;
    let g_limbs = g_ref.limbs();
    let g_len = g_limbs.len();
    let zero_g = g_len == 0;
    if zero_g {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let work_qn = &mut *qn;
    let remainder_n = &mut *z;
    let n_computed = exact_rational_quotient(
        numerator_magnitude,
        g_ref,
        work_qn,
        remainder_n,
        qn_capacity,
        scratch_capacity,
        cancel,
    );
    let n_value = match n_computed {
        Ok(n_value) => n_value,
        Err(error) => return Err(error),
    };
    let work_qd = &mut *qd;
    let remainder_d = &mut *z;
    let d_computed = exact_rational_quotient(
        denominator_magnitude,
        g_ref,
        work_qd,
        remainder_d,
        qd_capacity,
        scratch_capacity,
        cancel,
    );
    let d_value = match d_computed {
        Ok(d_value) => d_value,
        Err(error) => return Err(error),
    };
    let d_ref = &d_value;
    let d_limbs = d_ref.limbs();
    let d_len = d_limbs.len();
    let zero_d = d_len == 0;
    if zero_d {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    state.request_cancel();
    let completed = integer_from_parts(result_sign, n_value, cancel);
    match completed {
        Err(error) => Err(error),
        Ok(_) => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}
