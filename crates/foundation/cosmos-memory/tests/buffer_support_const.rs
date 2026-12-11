//! crate 外只依 base/Memory 的真实 u32 const 消费；精确值留内部独立 u128 参考。

use cosmos_foundation::{error_new_control_cost,cancellation_token_control_cost,
    checked_usize_to_u64_control_cost,checked_u64_to_usize_control_cost,
    native_u64_checked_binary_control_cost,checked_u64_binary_control_cost,checked_ceil_div_control_cost};
use cosmos_memory::{buffer_layout_for_capacity_control_cost,buffer_layout_capacity_control_cost,
    buffer_layout_allocation_bytes_control_cost,loan_control_costs,LoanControlCosts,two_buffer_query_control_cost};

const BASE: [Option<u64>;7] = [error_new_control_cost(),cancellation_token_control_cost(),
    checked_usize_to_u64_control_cost(),checked_u64_to_usize_control_cost(),
    native_u64_checked_binary_control_cost(),checked_u64_binary_control_cost(),checked_ceil_div_control_cost()];
const LAYOUT: [Option<u64>;3] = [buffer_layout_for_capacity_control_cost::<u32>(),
    buffer_layout_capacity_control_cost::<u32>(),buffer_layout_allocation_bytes_control_cost::<u32>()];
const LOAN: Option<LoanControlCosts> = loan_control_costs::<u32>();
const LOAN_FIELDS: Option<[u64;7]> = match LOAN {
    Some(value) => Some([value.len,value.capacity,value.slice,value.append,value.truncate,value.mut_slice,value.fill]),
    None => None,
};
const QUERY: Option<u64> = two_buffer_query_control_cost();

#[test]
fn external_u32_buffer_support_and_base_const_consumers() {
    assert!(BASE.into_iter().all(|value|value.is_some_and(|cost|cost > 0)));
    assert!(LAYOUT.into_iter().all(|value|value.is_some_and(|cost|cost > 0)));
    let fields = LOAN_FIELDS.expect("外部完整 u32 Loan const 必须可表示");
    assert!(fields.into_iter().all(|cost|cost > 0));
    assert!(QUERY.is_some_and(|cost|cost > 0));
    println!("external_u32 base={BASE:?} layout={LAYOUT:?} loan={fields:?} Q03B={QUERY:?}");
}
