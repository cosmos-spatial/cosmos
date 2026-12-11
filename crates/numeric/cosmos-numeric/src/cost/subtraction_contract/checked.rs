//! 必需来源逐项失效、非主导未知及受检乘加边界。

use super::super::{subtraction as sub,subtraction_query as q,arithmetic::frame};

#[test]
fn every_required_source_and_non_dominant_unknown_is_rejected() {
    for index in 0..14 {
        let mut leaf = q::inputs();
        match index {
            0=>leaf.numeric=None,1=>leaf.error=None,2=>leaf.bit=None,3=>leaf.capacity=None,
            4=>leaf.max=None,5=>leaf.limb=None,6=>leaf.len=None,7=>leaf.write=None,
            8=>leaf.range_to=None,9=>leaf.observe=None,10=>leaf.read=None,11=>leaf.construct=None,
            12=>leaf.limbs=None,13=>leaf.compare=None,_=>unreachable!(),
        }
        assert_eq!(q::compute(&leaf),None,"必需来源={index}");
    }
    for index in 0..2 { let mut children=[Some(1000);2];children[index]=None;assert_eq!(sub::plan(&children),None); }
    for index in 0..5 {
        let mut children=[Some(1000);5];children[index]=None;
        assert_eq!(sub::preflight(&children),None);assert_eq!(sub::step(&children),None);
    }
    for index in 0..4 { let mut children=[Some(1000);4];children[index]=None;assert_eq!(sub::finish(&children),None); }
    for index in 0..7 { let mut children=[Some(1000);7];children[index]=None;assert_eq!(sub::sub(&children),None); }
}

#[test]
fn zero_times_unknown_and_checked_add_multiply_boundaries() {
    assert_eq!(frame(&[(0,None)],&[]),None);
    assert_eq!(frame(&[],&[Some(1000),None]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX-1)),(1,Some(1))],&[]),Some(u64::MAX));
    assert_eq!(frame(&[(1,Some(u64::MAX))],&[Some(1)]),None);
    assert_eq!(frame(&[(2,Some(u64::MAX))],&[]),None);
    assert_eq!(frame(&[(0,Some(u64::MAX))],&[Some(u64::MAX)]),Some(u64::MAX));
    assert_eq!(sub::plan(&[Some(u64::MAX);2]),None);
    assert_eq!(sub::preflight(&[Some(u64::MAX);5]),None);
    assert_eq!(sub::step(&[Some(u64::MAX);5]),None);
    assert_eq!(sub::finish(&[Some(u64::MAX);4]),None);
    assert_eq!(sub::sub(&[Some(u64::MAX);7]),None);
}
