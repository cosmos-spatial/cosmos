//! 全部来源/child的未知，以及尺寸乘加边界；不借助固定数字快照。
use super::super::{multiplication as mul,multiplication_query as q,addition_query as a,arithmetic::frame};
#[test]
fn fourteen_sources_and_every_parent_child_are_strict() {
    for index in 0..14 {
        let mut leaf=a::inputs();
        match index {0=>leaf.numeric=None,1=>leaf.error=None,2=>leaf.bit=None,3=>leaf.binary=None,4=>leaf.capacity=None,
            5=>leaf.max=None,6=>leaf.limb=None,7=>leaf.len=None,8=>leaf.get_mut=None,9=>leaf.range_to=None,
            10=>leaf.observe=None,11=>leaf.read=None,12=>leaf.construct=None,13=>leaf.limbs=None,_=>unreachable!()}
        assert_eq!(q::compute(&leaf),None,"必需叶={index}");
    }
    for i in 0..5 {let mut c=[Some(1000);5];c[i]=None;assert_eq!(mul::bits(&c),None);assert_eq!(mul::step(&c),None);}
    for i in 0..2 {let mut c=[Some(1000);2];c[i]=None;assert_eq!(mul::plan(&c),None);}
    for i in 0..6 {let mut c=[Some(1000);6];c[i]=None;assert_eq!(mul::preflight(&c),None);assert_eq!(mul::finish(&c),None);}
    for i in 0..4 {let mut c=[Some(1000);4];c[i]=None;assert_eq!(mul::clear(&c),None);}
    for i in 0..8 {let mut c=[Some(1000);8];c[i]=None;assert_eq!(mul::mul(&c),None);}
}
#[test]
fn unknown_zero_product_and_checked_frame_limits_are_rejected() {
    assert_eq!(frame(&[(0,None)],&[]),None);assert_eq!(frame(&[],&[Some(1000),None]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX-1)),(1,Some(1))],&[]),Some(u64::MAX));
    assert_eq!(frame(&[(1,Some(u64::MAX))],&[Some(1)]),None);assert_eq!(frame(&[(2,Some(u64::MAX))],&[]),None);
    assert_eq!(frame(&[(0,Some(u64::MAX))],&[Some(u64::MAX)]),Some(u64::MAX));
    assert_eq!(mul::bits(&[Some(u64::MAX);5]),None);assert_eq!(mul::plan(&[Some(u64::MAX);2]),None);
    assert_eq!(mul::preflight(&[Some(u64::MAX);6]),None);assert_eq!(mul::clear(&[Some(u64::MAX);4]),None);
    assert_eq!(mul::step(&[Some(u64::MAX);5]),None);assert_eq!(mul::finish(&[Some(u64::MAX);6]),None);assert_eq!(mul::mul(&[Some(u64::MAX);8]),None);
}
