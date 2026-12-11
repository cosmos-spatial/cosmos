//! 完整外层按实际B/D/E受检；M2补第二真实Loan，不修改Runtime私有前件。
use super::super::{host::Out, phase_cost};
use crate::contract::resource::finish::finish;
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
pub(in crate::contract::rational::resource) fn fill_round_trip(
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
    let run_result = run_fill(ledger_ref, out_layout, scratch_layout, state, token);
    let finished = finish(ledger_ref, run_result, token);
    Ok(finished)
}
/// 临时块先真实填256字，再请求取消；再次fill_to必须Cancelled且长度仍256。
/// 两owner真实归还后封账；不补造取消，无清理分配，O(target)时间/存储。
fn run_fill(
    ledger: &ResourceLedger,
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
    let allocated = BudgetedBuffer::<u32, Building>::try_allocate(ledger, scratch_layout);
    let mut owner = match allocated {
        Ok(owner) => owner,
        Err(error) => return Err(error),
    };
    let owner_ref = &mut owner;
    let mut loan = owner_ref.loan();
    let layout_ref = &scratch_layout;
    let target = layout_ref.capacity();
    let too_small = target <= 256;
    if too_small {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let fill_first = &mut loan;
    let mut filled = fill_first.fill_to(256, u32::MAX, cancel);
    match filled {
        Ok(()) => (),
        Err(error) => return Err(error),
    }
    let read_before = &loan;
    let len_before = read_before.len();
    assert_eq!(len_before, 256);
    state.request_cancel();
    let fill_second = &mut loan;
    filled = fill_second.fill_to(target, u32::MAX, cancel);
    let read_after = &loan;
    let len_after = read_after.len();
    assert_eq!(len_after, 256);
    // 意外Ok映IIV，使旧finish保持该错，不能由末取消掩盖为预期Cancelled。
    match filled {
        Err(error) => Err(error),
        Ok(()) => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}
