//! 只验证新增来源和四父接缝，不重复旧组合器与算术矩阵。

use crate::cost::{i128_input as p, i128_input_query as q, integer_query, query};

#[test]
fn eight_sources_and_unused_complete_old_ceil_remain_strict() {
    for index in 0..8 {
        let mut input = q::inputs();
        match index {
            0 => input.numeric_complete=None, 1 => input.integer_complete=None,
            2 => input.error=None, 3 => input.observe=None, 4 => input.write=None,
            5 => input.range_to=None, 6 => input.natural_factory=None, 7 => input.integer_factory=None,
            _ => unreachable!(),
        }
        assert_eq!(q::compute(&input), None, "来源={index}");
    }
    let mut old = query::inputs();
    old.ceil = None;
    let missing_old = query::compute(&old);
    assert_eq!(missing_old, None);
    let mut input = q::inputs();
    input.numeric_complete = missing_old;
    assert_eq!(q::compute(&input), None);
    let mut integer = integer_query::inputs();
    integer.numeric_complete = missing_old;
    let mut input = q::inputs();
    input.integer_complete = integer_query::compute(&integer);
    assert_eq!(input.integer_complete, None);
    assert_eq!(q::compute(&input), None);
}

fn check_children<const N: usize>(parent: fn(&[Option<u64>;N])->Option<u64>, held: u128) {
    let held = u64::try_from(held).unwrap();
    for index in 0..N {
        let mut children = [Some(1000);N];
        children[index] = None;
        assert_eq!(parent(&children), None, "未知子链={index}");
        let mut children = [Some(0);N];
        children[index] = Some(u64::MAX-held);
        assert_eq!(parent(&children), Some(u64::MAX), "最大合法子链={index}");
        children[index] = Some(u64::MAX-held+1);
        assert_eq!(parent(&children), None, "溢出子链={index}");
    }
}

#[test]
fn every_parent_child_checks_unknown_maximum_and_one_unit_overflow() {
    let expected = super::reference::model();
    check_children(p::denominator, expected.held[0]);
    check_children(p::write, expected.held[1]);
    check_children(p::prefix, expected.held[2]);
    check_children(p::bind, expected.held[3]);
    let mut input = q::inputs();
    input.numeric_complete = Some(u64::MAX);
    input.write = Some(u64::MAX-u64::try_from(expected.held[1]).unwrap()+1);
    assert_eq!(q::compute(&input), None, "非主导新父溢出不得被最大旧支持遮盖");
}
