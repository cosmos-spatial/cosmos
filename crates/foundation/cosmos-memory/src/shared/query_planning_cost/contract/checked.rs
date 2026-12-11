//! 合成费用只验证实际受检聚合，不伪装成平台sizeof或真实存储申请故障。

use super::super::{arithmetic,leaves,query,sum};

#[test]
fn every_final_slot_and_non_dominant_child_unknown_rejects_actual_aggregate() {
    let leaf = leaves::compute();
    let iteration = sum::compute(&leaf);
    let baseline = query::inputs(leaf.size,iteration.total);
    for index in 0..baseline.held.len() {
        let mut sample = baseline;
        sample.held[index].1 = None;
        assert_eq!(query::aggregate(sample),None,"完整父项{index}未知必须拒绝");
    }
    for index in 0..baseline.children.len() {
        let mut sample = baseline;
        sample.children = [Some(1000),Some(64)];
        sample.children[index] = None;
        assert_eq!(query::aggregate(sample),None,"子链{index}未知不得被max吞掉");
    }
    // sum真实五子链中的非主导算术路径也必须传播，而不是仅核最终query的max。
    for index in 0..3 {
        let mut sample = leaf;
        match index { 0 => sample.base_add = None,1 => sample.base_mul = None,_ => sample.ok_or_else = None }
        assert_eq!(sum::compute(&sample).total,None,"sum受检子链{index}未知必须拒绝");
    }
    for index in 0..5 {
        let mut children = [Some(1000);5];
        children[index] = None;
        assert_eq!(arithmetic::frame(&[(1,Some(120))],&children),None,"完整max候选{index}");
    }
}

#[test]
fn actual_query_aggregate_rejects_add_multiply_zero_unknown_and_preserves_maximum() {
    let mut sample = query::inputs(Some(0),Some(0));
    sample.held = [(1,Some(0));9];
    sample.held[0].1 = Some(u64::MAX);
    sample.held[1].1 = Some(1);
    assert_eq!(query::aggregate(sample),None,"父项总和溢出必须拒绝");

    sample.held[1].1 = Some(0);
    sample.children[0] = Some(1);
    assert_eq!(query::aggregate(sample),None,"真实父加子溢出必须拒绝");

    sample.held[0] = (14,Some(u64::MAX/14+1));
    sample.children = [Some(0);2];
    assert_eq!(query::aggregate(sample),None,"真实计数乘积溢出必须拒绝");

    sample.held[0] = (0,None);
    assert_eq!(query::aggregate(sample),None,"零乘未知不能变成已知零");
    sample.held[0] = (0,Some(u64::MAX));
    assert_eq!(query::aggregate(sample),Some(0),"零乘已知是精确零");

    sample.held[0] = (1,Some(u64::MAX-1000));
    sample.children = [Some(1000),Some(64)];
    assert_eq!(query::aggregate(sample),Some(u64::MAX),"最大合法父加子应保留");
    sample.children = [Some(64),Some(1000)];
    assert_eq!(query::aggregate(sample),Some(u64::MAX),"每个子链都能主导");
    sample.held[0] = (u64::MAX,Some(1));
    sample.children = [Some(0);2];
    assert_eq!(query::aggregate(sample),Some(u64::MAX),"最大合法乘积应保留");
}
