//! 六来源及两个有子链父的未知、非主导未知和父加子溢出；不重旧组合器矩阵。

use super::super::{integer, integer_query, query};

#[test]
fn six_sources_and_unused_old_ceil_remain_strict() {
    for index in 0..6 {
        let mut input = integer_query::inputs();
        match index { 0=>input.numeric_complete=None,1=>input.error=None,2=>input.observe=None,
            3=>input.limbs=None,4=>input.len=None,5=>input.natural_compare=None,_=>unreachable!() }
        assert_eq!(integer_query::compute(&input),None,"来源={index}");
    }
    let mut old = query::inputs();
    old.ceil = None;
    let mut input = integer_query::inputs();
    input.numeric_complete = query::compute(&old);
    assert_eq!(input.numeric_complete,None);
    assert_eq!(integer_query::compute(&input),None);
}

#[test]
fn construct_and_compare_children_reject_unknown_and_parent_overflow() {
    let expected = super::reference::model();
    for index in 0..4 {
        let mut children = [Some(1000);4];
        children[index] = None;
        assert_eq!(integer::construct(&children),None);
        assert_eq!(integer::compare(&children),None);
    }
    for (parent,held) in [(integer::construct as fn(&[Option<u64>;4])->Option<u64>,expected.held[2]),
        (integer::compare as fn(&[Option<u64>;4])->Option<u64>,expected.held[3])] {
        let held = u64::try_from(held).unwrap();
        for index in 0..4 {
            let mut children = [Some(0);4];
            children[index] = Some(u64::MAX-held);
            assert_eq!(parent(&children),Some(u64::MAX));
            children[index] = Some(u64::MAX-held+1);
            assert_eq!(parent(&children),None);
        }
    }
}
