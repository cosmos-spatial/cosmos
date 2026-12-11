//! 十五来源、十二父串行子链及受检尺寸与乘加的失败传播。
use super::super::{gcd as g,gcd_query as q,arithmetic::frame};
#[test]
fn fifteen_sources_and_parent_children_are_strict() {
    for index in 0..15 {let mut leaf=q::inputs(); match index {0=>leaf.old.numeric=None,1=>leaf.old.error=None,2=>leaf.old.bit=None,3=>leaf.old.binary=None,4=>leaf.old.capacity=None,5=>leaf.old.max=None,6=>leaf.old.limb=None,7=>leaf.old.len=None,8=>leaf.old.get_mut=None,9=>leaf.old.range_to=None,10=>leaf.old.observe=None,11=>leaf.old.read=None,12=>leaf.old.construct=None,13=>leaf.old.limbs=None,14=>leaf.division=None,_=>unreachable!()} assert_eq!(q::compute(&leaf),None,"来源={index}");}
    macro_rules! strict {($f:ident,$n:expr)=>{{for i in 0..$n {let mut c=[Some(1000);$n];c[i]=None;assert_eq!(g::$f(&c),None);}assert_eq!(g::$f(&[Some(u64::MAX);$n]),None);}};}
    strict!(bits,3);strict!(plan,2);strict!(check,5);strict!(copy_step,5);strict!(copy,2);strict!(prefix,4);strict!(remainder,7);strict!(pack,2);strict!(finish_short,4);strict!(short,3);strict!(work,4);strict!(public,6);
}
#[test]
fn full_frame_unknown_product_sum_and_exact_u64_boundary() {
    assert_eq!(frame(&[(0,None)],&[]),None);assert_eq!(frame(&[],&[Some(1000),None]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX-1)),(1,Some(1))],&[]),Some(u64::MAX));
    assert_eq!(frame(&[(1,Some(u64::MAX))],&[Some(1)]),None);assert_eq!(frame(&[(2,Some(u64::MAX))],&[]),None);
    assert_eq!(frame(&[(0,Some(u64::MAX))],&[Some(u64::MAX)]),Some(u64::MAX));
}
