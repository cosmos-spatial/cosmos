//! 必需来源、非主导未知与受检尺寸算术边界。

use super::super::{left_shift as shl,left_shift_query as q,arithmetic::frame};

#[test]
fn all_required_sources_including_u64_to_usize_and_non_dominant_unknown_are_strict() {
    for index in 0..15 {
        let mut leaf=q::inputs();
        match index {0=>leaf.numeric=None,1=>leaf.error=None,2=>leaf.bit=None,3=>leaf.binary=None,4=>leaf.capacity=None,
            5=>leaf.max=None,6=>leaf.limb=None,7=>leaf.len=None,8=>leaf.write=None,9=>leaf.range_to=None,
            10=>leaf.observe=None,11=>leaf.read=None,12=>leaf.construct=None,13=>leaf.limbs=None,14=>leaf.to_usize=None,_=>unreachable!()}
        assert_eq!(q::compute(&leaf),None,"必需来源={index}");
    }
    for index in 0..5 {
        let mut children=[Some(1000);5];children[index]=None;
        assert_eq!(shl::bits(&children),None);assert_eq!(shl::preflight(&children),None);
        assert_eq!(shl::step(&children),None);assert_eq!(shl::finish(&children),None);
    }
    for index in 0..2 {let mut children=[Some(1000);2];children[index]=None;assert_eq!(shl::plan(&children),None);}
    for index in 0..8 {let mut children=[Some(1000);8];children[index]=None;assert_eq!(shl::shl(&children),None);}
}

#[test]
fn zero_times_unknown_and_checked_size_add_multiply_overflow_are_rejected() {
    assert_eq!(frame(&[(0,None)],&[]),None);assert_eq!(frame(&[],&[Some(1000),None]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX-1)),(1,Some(1))],&[]),Some(u64::MAX));
    assert_eq!(frame(&[(1,Some(u64::MAX))],&[Some(1)]),None);
    assert_eq!(frame(&[(2,Some(u64::MAX))],&[]),None);
    assert_eq!(frame(&[(0,Some(u64::MAX))],&[Some(u64::MAX)]),Some(u64::MAX));
    assert_eq!(shl::bits(&[Some(u64::MAX);5]),None);assert_eq!(shl::plan(&[Some(u64::MAX);2]),None);
    assert_eq!(shl::preflight(&[Some(u64::MAX);5]),None);assert_eq!(shl::step(&[Some(u64::MAX);5]),None);
    assert_eq!(shl::finish(&[Some(u64::MAX);5]),None);assert_eq!(shl::shl(&[Some(u64::MAX);8]),None);
}
