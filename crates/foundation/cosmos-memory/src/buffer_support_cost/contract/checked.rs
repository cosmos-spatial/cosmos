//! 从真实私有输入开始注入未知/极值，承接迁移前完整失败义务。

use crate::BufferElement;
use super::super::{arithmetic::frame,layout,loan,two_buffer_query};

#[test]
fn strict_composition_rejects_unknown_before_zero_and_maximum_and_checks_overflow() {
    assert_eq!(frame(&[(0,None)],&[]),None);
    assert_eq!(frame(&[(0,Some(u64::MAX))],&[]),Some(0));
    assert_eq!(frame(&[(2,Some(u64::MAX/2+1))],&[]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX)),(1,Some(1))],&[]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX))],&[Some(1)]),None);
    assert_eq!(frame(&[],&[Some(u64::MAX),None]),None);
    assert_eq!(frame(&[],&[None,Some(u64::MAX)]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX-1))],&[Some(1)]),Some(u64::MAX));
    assert_eq!(frame(&[(u64::MAX,Some(1))],&[]),Some(u64::MAX));
}

fn layout_field(input: &mut layout::Inputs, index: usize) -> &mut Option<u64> {
    match index { 0 => &mut input.error,1 => &mut input.native_add,2 => &mut input.base_add,
        3 => &mut input.base_to_usize,_ => &mut input.base_to_u64 }
}

#[test]
fn each_required_factory_leaf_fails_without_coupling_capacity_or_allocation_queries() {
    let capacity = const { layout::buffer_layout_capacity_control_cost::<u32>() }.unwrap();
    let allocation = const { layout::buffer_layout_allocation_bytes_control_cost::<u32>() }.unwrap();
    for index in 0..5 {
        for bad in [None,Some(u64::MAX)] {
            let mut sample = layout::inputs();
            // 先令另一个来源明显主导，仍不能忽略当前非主导 None。
            if index == 0 { sample.base_add = Some(1_000_000); }
            else { sample.error = Some(1_000_000); }
            *layout_field(&mut sample,index) = bad;
            assert_eq!(layout::compute::<u32>(&sample),None,"工厂必需来源 {index}={bad:?}");
            assert_eq!(layout::buffer_layout_capacity_control_cost::<u32>(),Some(capacity));
            assert_eq!(layout::buffer_layout_allocation_bytes_control_cost::<u32>(),Some(allocation));
        }
    }
}

fn check_loan<T: BufferElement>() {
    let normal = loan::compute::<T>(&loan::inputs()).unwrap();
    assert!(normal.len > 0);
    for index in 0..2 {
        for bad in [None,Some(u64::MAX)] {
            let mut sample = loan::inputs();
            if index == 0 { sample.error = bad; } else { sample.token = bad; }
            assert!(loan::compute::<T>(&sample).is_none(),
                "{} 的完整 Loan 必需来源 {index}={bad:?}，不能只保留 len",core::any::type_name::<T>());
        }
    }
}

#[test]
fn whole_loan_error_and_token_unknown_or_max_reject_before_any_projection() {
    // u8/u64 error MAX 接续原 Bitmap/loan-write 两处注入；u32 token MAX 接续历史 RED。
    check_loan::<u8>();
    check_loan::<u32>();
    check_loan::<u64>();
}

#[test]
fn every_required_query_leaf_propagates_unknown_and_non_dominant_overflow() {
    assert!(two_buffer_query::compute(&two_buffer_query::inputs()).is_some());
    for index in 0..3 {
        for bad in [None,Some(u64::MAX)] {
            let mut sample = two_buffer_query::inputs();
            match index { 0 => sample.error = bad,1 => sample.base_to_u64 = bad,_ => sample.base_add = bad }
            assert_eq!(two_buffer_query::compute(&sample),None,"Q03B 必需来源 {index}={bad:?}");
        }
    }
}
