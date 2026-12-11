//! 三个实际元素的完整图对照；参考图和失败注入分别维护。

use crate::BufferElement;
use super::{layout,loan,two_buffer_query};

mod reference;
mod checked;

fn check_element<T: BufferElement>() {
    let actual_layout = const { [layout::buffer_layout_for_capacity_control_cost::<T>(),
        layout::buffer_layout_capacity_control_cost::<T>(),
        layout::buffer_layout_allocation_bytes_control_cost::<T>()] };
    let expected_layout = reference::layout::<T>();
    for (index,(actual,expected)) in actual_layout.into_iter().zip(expected_layout).enumerate() {
        assert_eq!(actual.map(u128::from),Some(expected),"{} Layout查询 {index}",core::any::type_name::<T>());
    }
    let actual = const { loan::loan_control_costs::<T>() }.unwrap();
    let actual_loan = [actual.len,actual.capacity,actual.slice,actual.append,actual.truncate,actual.mut_slice,actual.fill];
    let expected_loan = reference::loan::<T>();
    assert_eq!(actual_loan.map(u128::from),expected_loan,"{} 完整七字段 Loan",core::any::type_name::<T>());
    std::println!("buffer_support.{} layout={expected_layout:?} loan={actual_loan:?}",core::any::type_name::<T>());
}

#[test]
fn independent_u128_all_layout_loan_and_query_graphs_match_actual_types() {
    check_element::<u8>();
    check_element::<u32>();
    check_element::<u64>();
    let actual = const { two_buffer_query::two_buffer_query_control_cost() };
    let expected = reference::two_buffer_query();
    assert_eq!(actual.map(u128::from),Some(expected),"完整 Q03B 图");
    std::println!("buffer_support.Q03B={expected}");
}
