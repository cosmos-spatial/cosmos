//! 六字段真实聚合及整体上游失败；独立u128复用位于原permutation合同。

use super::{aggregate,inputs::{self,Inputs}};
use crate::u64_cost::{leaves,loan};

const BASE: Inputs = Inputs {
    bitmap: [Some(1),Some(2),Some(3),Some(4)],
    layout: [Some(5),Some(6)],two_buffer_cost_query: Some(7),
};

#[test]
fn every_bitmap_support_option_and_each_layout_maximum_uses_actual_aggregate() {
    for index in 0..BASE.bitmap.len() {
        let mut sample = BASE;
        sample.bitmap[index] = None;
        assert_eq!(aggregate::compute(sample),None,"Bitmap字段{index}未知必须拒绝完整记录");
    }
    for index in 0..BASE.layout.len() {
        let mut sample = BASE;
        sample.layout[index] = Some(1000);
        assert_eq!(aggregate::compute(sample).unwrap().layout,1000,"Layout候选{index}必须能主导");
        sample.layout[1-index] = None;
        assert_eq!(aggregate::compute(sample),None,"非主导Layout未知不能被max吞掉");
    }
    let mut sample = BASE;
    sample.two_buffer_cost_query = None;
    assert_eq!(aggregate::compute(sample),None,"查询未知必须拒绝完整记录");
    sample = BASE;
    sample.bitmap = [Some(u64::MAX);4];
    sample.layout = [Some(u64::MAX);2];
    sample.two_buffer_cost_query = Some(u64::MAX);
    let maximum = aggregate::compute(sample).unwrap();
    assert_eq!([maximum.bytes,maximum.prepare,maximum.reset,maximum.mark,maximum.layout,maximum.two_buffer_cost_query],[u64::MAX;6]);
}

#[test]
fn whole_loan_and_bitmap_failures_reject_through_production_unpack_paths() {
    let leaf = leaves::compute().unwrap();
    assert!(inputs::from_loan(&leaf,None).is_none(),"Loan整体失败不能只取所需字段");
    assert!(inputs::from_bitmap(None,[Some(5),Some(6)],Some(7)).is_none(),"Bitmap整体失败不能被投影隐藏");
    // 完整 u8 Loan 的 error MAX 注入由 Memory 私有组合接续。
    let mut bad_loan = loan::compute::<u8>().unwrap();
    bad_loan.capacity = u64::MAX;
    assert!(inputs::from_loan(&leaf,Some(bad_loan)).is_none(),"真实Bitmap子链溢出经同一解包路径拒绝");
}
