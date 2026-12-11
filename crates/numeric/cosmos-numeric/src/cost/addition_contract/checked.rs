//! 真实私有成本组合接缝：逐必需来源 None 与乘加边界。

use super::super::{addition as a,addition_standard as s,addition_query as q,arithmetic::frame};

#[test]
fn every_required_source_and_non_dominant_unknown_is_rejected() {
    for index in 0..14 {
        let mut leaf=q::inputs();
        match index {
            0=>leaf.numeric=None,1=>leaf.error=None,2=>leaf.bit=None,3=>leaf.binary=None,
            4=>leaf.capacity=None,5=>leaf.max=None,6=>leaf.limb=None,7=>leaf.len=None,
            8=>leaf.get_mut=None,9=>leaf.range_to=None,10=>leaf.observe=None,11=>leaf.read=None,
            12=>leaf.construct=None,13=>leaf.limbs=None,_=>unreachable!(),
        }
        assert_eq!(q::compute(&leaf),None,"必需来源={index}");
    }
    for i in 0..3 { let mut c=[Some(1000);3];c[i]=None;assert_eq!(a::bits(&c),None);assert_eq!(s::range_get(&c),None); }
    for i in 0..2 { let mut c=[Some(1000);2];c[i]=None;assert_eq!(a::plan(&c),None);assert_eq!(a::write(&c),None);assert_eq!(s::index_mut(&c),None);assert_eq!(s::offset_len(&c),None); }
    for i in 0..5 { let mut c=[Some(1000);5];c[i]=None;assert_eq!(a::preflight(&c),None);assert_eq!(a::step(&c),None);assert_eq!(a::finish(&c),None);assert_eq!(a::add(&c),None); }
    assert_eq!(s::get_mut(None),None);assert_eq!(s::get_mut_cost(None),None);
    assert_eq!(s::checked_sub(None),None);assert_eq!(s::range_to(None),None);assert_eq!(s::slice_range_to(None),None);assert_eq!(s::range_to_cost(None),None);
}

#[test]
fn zero_times_unknown_and_checked_add_multiply_boundaries() {
    assert_eq!(frame(&[(0,None)],&[]),None);
    assert_eq!(frame(&[],&[Some(1000),None]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX-1)),(1,Some(1))],&[]),Some(u64::MAX));
    assert_eq!(frame(&[(1,Some(u64::MAX))],&[Some(1)]),None);
    assert_eq!(frame(&[(2,Some(u64::MAX))],&[]),None);
    assert_eq!(frame(&[(0,Some(u64::MAX))],&[Some(u64::MAX)]),Some(u64::MAX));
    assert_eq!(a::bits(&[Some(u64::MAX);3]),None);assert_eq!(a::plan(&[Some(u64::MAX);2]),None);
    assert_eq!(a::preflight(&[Some(u64::MAX);5]),None);assert_eq!(a::write(&[Some(u64::MAX);2]),None);
    assert_eq!(a::step(&[Some(u64::MAX);5]),None);assert_eq!(a::finish(&[Some(u64::MAX);5]),None);assert_eq!(a::add(&[Some(u64::MAX);5]),None);
    assert_eq!(s::index_mut(&[Some(u64::MAX);2]),None);assert_eq!(s::checked_sub(Some(u64::MAX)),None);
    assert_eq!(s::range_get(&[Some(u64::MAX);3]),None);assert_eq!(s::offset_len(&[Some(u64::MAX);2]),None);
}
