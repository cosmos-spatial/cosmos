//! 完整外层按实际B/D/E受检；M2补第二真实Loan，不修改Runtime私有前件。
use super::{cost, run::run_owned};
use crate::contract::resource::finish::finish;
use crate::{
    IntegerSign, common::observe, integer_from_parts, natural_from_canonical_limbs,
    rational_normalization_capacity,
};
use cosmos_foundation::{
    CancellationState, Error, ErrorCode, Result,
    checked::{checked_add, checked_mul, checked_sub, checked_usize_to_u64},
};
use cosmos_memory::{BufferLayout, LoanBuffer};
use cosmos_runtime::LedgerSnapshot;
use cosmos_runtime::{ResourceLedger, resource_entry_control_cost, two_buffer_control_cost};
use core::{cmp::Ordering, mem::size_of};
pub(super) type Out = (Result<Ordering>, LedgerSnapshot);
/// 实际不交输入与独立state计B，两个完整块计D；清理实际完成后唯一finish。
/// 准备错误不伪造快照，业务原错和seal优先，仅成功末观察取消；O(1)准备，业务O(K³)，无借用逃逸。
pub(super) fn rational_round_trip(
    n: &[u32],
    n_sign: IntegerSign,
    d: &[u32],
    d_sign: IntegerSign,
    expected_n: &[u32],
    expected_sign: IntegerSign,
    expected_d: &[u32],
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
    let en_len = expected_n.len();
    let ed_len = expected_d.len();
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
    checked = checked_usize_to_u64(en_len);
    let en_count = match checked {
        Some(en_count) => en_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_usize_to_u64(ed_len);
    let ed_count = match checked {
        Some(ed_count) => ed_count,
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
    let pair_count = match checked {
        Some(pair_count) => pair_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_add(en_count, ed_count);
    let expected_count = match checked {
        Some(expected_count) => expected_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_add(pair_count, expected_count);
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
    let en_natural = natural_from_canonical_limbs(expected_n, token);
    let en_value = match en_natural {
        Ok(en_value) => en_value,
        Err(error) => return Err(error),
    };
    let en_constructed = integer_from_parts(expected_sign, en_value, token);
    let en_integer = match en_constructed {
        Ok(en_integer) => en_integer,
        Err(error) => return Err(error),
    };
    let en_ref = &en_integer;
    let ed_natural = natural_from_canonical_limbs(expected_d, token);
    let ed_value = match ed_natural {
        Ok(ed_value) => ed_value,
        Err(error) => return Err(error),
    };
    let ed_ref = &ed_value;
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
    checked = const { cost::static_control() };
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
    let run_result = run_owned(
        ledger_ref,
        n_ref,
        d_ref,
        en_ref,
        ed_ref,
        qn_capacity_ref,
        qd_capacity_ref,
        g_capacity_ref,
        scratch_capacity_ref,
        out_layout,
        scratch_layout,
        token,
    );
    let finished = finish(ledger_ref, run_result, token);
    Ok(finished)
}
/// 实际不交输入与独立state计B，两个完整块计D；清理实际完成后唯一finish。
/// 准备错误不伪造快照，业务原错和seal优先，仅成功末观察取消；O(1)准备，业务O(K³)，无借用逃逸。
pub(super) fn after_run_cancel_round_trip(
    n: &[u32],
    n_sign: IntegerSign,
    d: &[u32],
    d_sign: IntegerSign,
    expected_n: &[u32],
    expected_sign: IntegerSign,
    expected_d: &[u32],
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
    let en_len = expected_n.len();
    let ed_len = expected_d.len();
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
    checked = checked_usize_to_u64(en_len);
    let en_count = match checked {
        Some(en_count) => en_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_usize_to_u64(ed_len);
    let ed_count = match checked {
        Some(ed_count) => ed_count,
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
    let pair_count = match checked {
        Some(pair_count) => pair_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_add(en_count, ed_count);
    let expected_count = match checked {
        Some(expected_count) => expected_count,
        None => return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    };
    checked = checked_add(pair_count, expected_count);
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
    let en_natural = natural_from_canonical_limbs(expected_n, token);
    let en_value = match en_natural {
        Ok(en_value) => en_value,
        Err(error) => return Err(error),
    };
    let en_constructed = integer_from_parts(expected_sign, en_value, token);
    let en_integer = match en_constructed {
        Ok(en_integer) => en_integer,
        Err(error) => return Err(error),
    };
    let en_ref = &en_integer;
    let ed_natural = natural_from_canonical_limbs(expected_d, token);
    let ed_value = match ed_natural {
        Ok(ed_value) => ed_value,
        Err(error) => return Err(error),
    };
    let ed_ref = &ed_value;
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
    checked = const { cost::static_control() };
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
    let run_result = run_owned(
        ledger_ref,
        n_ref,
        d_ref,
        en_ref,
        ed_ref,
        qn_capacity_ref,
        qd_capacity_ref,
        g_capacity_ref,
        scratch_capacity_ref,
        out_layout,
        scratch_layout,
        token,
    );
    state.request_cancel();
    let finished = finish(ledger_ref, run_result, token);
    Ok(finished)
}
