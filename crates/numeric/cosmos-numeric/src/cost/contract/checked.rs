//! 私有组合接缝的未知传播及受检边界，不改变公共报价接口。

use super::super::{arithmetic::frame, standard, common, natural, compare, capacity, accessors, query};

#[test]
fn complete_query_rejects_each_unknown_source() {
    for index in 0..10 {
        let mut input = query::inputs();
        match index {
            0 => input.error = None, 1 => input.token = None, 2 => input.to_u64 = None,
            3 => input.binary = None, 4 => input.ceil = None, 5 => input.layout_factory = None,
            6 => input.layout_capacity = None, 7 => input.len = None, 8 => input.get = None,
            9 => input.leading = None, _ => unreachable!(),
        }
        assert_eq!(query::compute(&input), None, "未知来源序号={index}");
    }
    assert_eq!(standard::metadata(None), None);
    assert_eq!(standard::len(None), None);
    assert_eq!(standard::index(&[Some(1000),None]), None);
    assert_eq!(standard::get(None), None);
    assert_eq!(standard::leading(None), None);
    assert_eq!(common::observe(Some(1000),None), None);
    assert_eq!(common::read(Some(1000),None), None);
    assert_eq!(accessors::limb_capacity(None), None);
    for i in 0..7 { let mut c = [Some(1000);7]; c[i] = None; assert_eq!(natural::construct(&c),None); }
    for i in 0..3 {
        let mut c = [Some(1000);3]; c[i] = None;
        assert_eq!(compare::step(&c),None);
        assert_eq!(compare::compare(&c),None);
        assert_eq!(capacity::capacity(&c),None);
    }
}

#[test]
fn zero_times_unknown_and_add_multiply_boundaries() {
    assert_eq!(frame(&[(0,None)],&[]),None);
    assert_eq!(frame(&[],&[Some(1000),None,Some(64)]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX-1)),(1,Some(1))],&[]),Some(u64::MAX));
    assert_eq!(frame(&[(1,Some(u64::MAX))],&[Some(1)]),None);
    assert_eq!(frame(&[(2,Some(u64::MAX))],&[]),None);
    assert_eq!(frame(&[(0,Some(u64::MAX))],&[Some(u64::MAX)]),Some(u64::MAX));
    assert_eq!(natural::construct(&[Some(u64::MAX);7]),None);
    assert_eq!(compare::step(&[Some(u64::MAX);3]),None);
    assert_eq!(compare::compare(&[Some(u64::MAX);3]),None);
    assert_eq!(capacity::capacity(&[Some(u64::MAX);3]),None);
    assert_eq!(standard::metadata(Some(u64::MAX)),None);
    assert_eq!(standard::index(&[Some(u64::MAX),Some(1)]),None);
}
