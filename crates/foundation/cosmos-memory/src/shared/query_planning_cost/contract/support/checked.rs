//! 对新入口实际接入的frame/Inputs注入合成未知与边界，不模拟真实分配故障。

use super::super::super::{attach_query, control_layout, leaves};

#[test]
fn actual_attach_aggregate_propagates_every_required_slot_and_child() {
    let baseline = attach_query::inputs(&leaves::compute());
    for index in 0..baseline.held.len() {
        let mut sample = baseline;
        sample.held[index].1 = None;
        assert_eq!(attach_query::aggregate(sample), None, "attach父项{index}");
    }
    for index in 0..baseline.children.len() {
        let mut sample = baseline;
        sample.children = [Some(1000), Some(64), Some(32), Some(1)];
        sample.children[index] = None;
        assert_eq!(attach_query::aggregate(sample), None, "attach子项{index}未知不得被max吞掉");
    }
}

#[test]
fn actual_attach_aggregate_checks_zero_unknown_overflow_and_legal_limits() {
    let mut sample = attach_query::inputs(&leaves::compute());
    sample.held.fill((1, Some(0)));
    sample.children.fill(Some(0));
    sample.held[0] = (0, None);
    assert_eq!(attach_query::aggregate(sample), None, "0×None仍未知");
    sample.held[0] = (5, Some(u64::MAX/5+1));
    assert_eq!(attach_query::aggregate(sample), None, "attach乘积溢出");
    sample.held[0] = (1, Some(u64::MAX));
    sample.held[1] = (1, Some(1));
    assert_eq!(attach_query::aggregate(sample), None, "attach父项相加溢出");
    sample.held[1] = (1, Some(0));
    sample.children[0] = Some(1);
    assert_eq!(attach_query::aggregate(sample), None, "attach父加子溢出");
    sample.held[0] = (1, Some(u64::MAX-1000));
    sample.children = [Some(64), Some(1000), Some(32), Some(1)];
    assert_eq!(attach_query::aggregate(sample), Some(u64::MAX), "最大合法父加子");
    sample.held[0] = (u64::MAX, Some(1));
    sample.children.fill(Some(0));
    assert_eq!(attach_query::aggregate(sample), Some(u64::MAX), "最大合法乘积");
    sample.held[0] = (0, Some(u64::MAX));
    assert_eq!(attach_query::aggregate(sample), Some(0), "零乘已知精确为零");
}

#[test]
fn actual_layout_aggregate_requires_both_complete_branches_and_non_dominant_children() {
    let baseline = control_layout::inputs::<u64>();
    for index in 0..baseline.for_type.len() {
        let mut sample = baseline;
        sample.for_type[index].1 = None;
        assert_eq!(control_layout::aggregate(sample), None, "for_type父项{index}");
    }
    for index in 0..baseline.allocation_bytes.len() {
        let mut sample = baseline;
        sample.allocation_bytes[index].1 = None;
        assert_eq!(control_layout::aggregate(sample), None, "allocation_bytes父项{index}");
    }
    for index in 0..baseline.for_type_children.len() {
        let mut sample = baseline;
        sample.for_type_children = [Some(1000), Some(64), Some(32), Some(1)];
        sample.for_type_children[index] = None;
        assert_eq!(control_layout::aggregate(sample), None, "for_type子项{index}");
    }
    let mut sample = baseline;
    sample.for_type_children.fill(Some(1000));
    sample.allocation_bytes_children = [None];
    assert_eq!(control_layout::aggregate(sample), None, "非主导allocation_bytes未知仍必须拒绝");
}

fn layout_terms(inputs: &mut control_layout::Inputs, factory: bool) -> &mut [(u64, Option<u64>)] {
    if factory { &mut inputs.for_type } else { &mut inputs.allocation_bytes }
}

#[test]
fn actual_layout_branches_check_zero_unknown_overflow_and_legal_limits() {
    for factory in [true, false] {
        let mut sample = control_layout::inputs::<u64>();
        sample.for_type.fill((1, Some(0)));
        sample.allocation_bytes.fill((1, Some(0)));
        sample.for_type_children.fill(Some(0));
        sample.allocation_bytes_children.fill(Some(0));
        layout_terms(&mut sample, factory)[0] = (0, None);
        assert_eq!(control_layout::aggregate(sample), None, "分支{factory}的0×None");
        layout_terms(&mut sample, factory)[0] = (2, Some(u64::MAX/2+1));
        assert_eq!(control_layout::aggregate(sample), None, "分支{factory}乘积溢出");
        layout_terms(&mut sample, factory)[0] = (1, Some(u64::MAX));
        layout_terms(&mut sample, factory)[1] = (1, Some(1));
        assert_eq!(control_layout::aggregate(sample), None, "分支{factory}父项相加溢出");
        layout_terms(&mut sample, factory)[1] = (1, Some(0));
        if factory { sample.for_type_children[0] = Some(1); }
        else { sample.allocation_bytes_children[0] = Some(1); }
        assert_eq!(control_layout::aggregate(sample), None, "分支{factory}父加子溢出");
        layout_terms(&mut sample, factory)[0] = (1, Some(u64::MAX-1));
        assert_eq!(control_layout::aggregate(sample), Some(u64::MAX), "分支{factory}最大合法父加子");
        sample.for_type_children.fill(Some(0));
        sample.allocation_bytes_children.fill(Some(0));
        layout_terms(&mut sample, factory)[0] = (u64::MAX, Some(1));
        assert_eq!(control_layout::aggregate(sample), Some(u64::MAX), "分支{factory}最大合法乘积");
        layout_terms(&mut sample, factory)[0] = (0, Some(u64::MAX));
        assert_eq!(control_layout::aggregate(sample), Some(0), "分支{factory}零乘已知");
    }
}
