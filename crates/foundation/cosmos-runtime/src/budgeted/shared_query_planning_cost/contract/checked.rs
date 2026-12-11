//! 对生产最终Inputs/aggregate注入合成费用，覆盖RED关系及所有受检运算方向。

use super::super::{aggregate::aggregate, inputs, query::shared_result_query_planning_control_cost};

#[test]
fn actual_shared_result_aggregate_propagates_every_required_slot_and_child() {
    let baseline = inputs::inputs(Some(1000), Some(64), Some(32));
    for index in 0..baseline.held.len() {
        let mut sample = baseline;
        sample.held[index].1 = None;
        assert_eq!(aggregate(sample), None, "完整父槽{index}未知必须拒绝");
    }
    for index in 0..baseline.children.len() {
        let mut sample = baseline;
        sample.children[index] = None;
        assert_eq!(aggregate(sample), None, "子项{index}未知不得被max吞掉");
    }
}

#[test]
fn actual_shared_result_aggregate_rejects_same_red_external_unknown_relation() {
    let mut sample = inputs::inputs(None, Some(1000), Some(64));
    sample.held.fill((1, Some(0)));
    sample.held[0] = (1, Some(120));
    assert_eq!(aggregate(sample), None, "真实第一个子项two_buffer_query=None，另两Some1000/64、parent120必须拒绝");
    const ACTUAL_UNKNOWN: Option<u64> = shared_result_query_planning_control_cost(None);
    assert_eq!(ACTUAL_UNKNOWN, None, "公开外部参数None必须传播");
}

#[test]
fn actual_shared_result_aggregate_checks_zero_unknown_overflow_and_legal_limits() {
    let mut sample = inputs::inputs(Some(0), Some(0), Some(0));
    sample.held.fill((1, Some(0)));
    sample.held[0] = (0, None);
    assert_eq!(aggregate(sample), None, "0×None不能退化成已知零");
    sample.held[0] = (59, Some(u64::MAX/59+1));
    assert_eq!(aggregate(sample), None, "Pair计数乘积溢出");
    sample.held[0] = (1, Some(u64::MAX));
    sample.held[1] = (1, Some(1));
    assert_eq!(aggregate(sample), None, "父项求和溢出");
    sample.held[1] = (1, Some(0));
    sample.children[0] = Some(1);
    assert_eq!(aggregate(sample), None, "父加子溢出");
    sample.held[0] = (0, Some(u64::MAX));
    sample.children.fill(Some(0));
    assert_eq!(aggregate(sample), Some(0), "零乘已知精确为零");
    for dominant in 0..sample.children.len() {
        sample.held[0] = (1, Some(u64::MAX-1000));
        sample.children = [Some(64), Some(32), Some(1)];
        sample.children[dominant] = Some(1000);
        assert_eq!(aggregate(sample), Some(u64::MAX), "子项{dominant}可主导最大合法费用");
    }
    sample.held[0] = (u64::MAX, Some(1));
    sample.children.fill(Some(0));
    assert_eq!(aggregate(sample), Some(u64::MAX), "最大合法乘积");
    assert_eq!(shared_result_query_planning_control_cost(Some(u64::MAX)), None, "公开路径真实父加子溢出");
}
