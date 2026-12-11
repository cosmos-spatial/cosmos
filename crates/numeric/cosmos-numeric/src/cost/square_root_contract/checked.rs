//! 十六来源、九新父/六依赖父及尺寸和乘加的严格未知边界。
use super::super::{square_root as q,square_root_query as query,division as d,arithmetic::frame};
#[test]
fn all_sources_and_all_fifteen_parent_children_are_strict() {
    for index in 0..16 {let mut leaf=query::inputs();match index {0=>leaf.old.numeric=None,1=>leaf.old.error=None,2=>leaf.old.bit=None,3=>leaf.old.binary=None,4=>leaf.old.capacity=None,5=>leaf.old.max=None,6=>leaf.old.limb=None,7=>leaf.old.len=None,8=>leaf.old.get_mut=None,9=>leaf.old.range_to=None,10=>leaf.old.observe=None,11=>leaf.old.read=None,12=>leaf.old.construct=None,13=>leaf.old.limbs=None,14=>leaf.ceil=None,15=>leaf.to_usize=None,_=>unreachable!()} assert_eq!(query::compute(&leaf),None,"来源={index}");}
    macro_rules! strict {($m:ident,$f:ident,$n:expr)=>{{for i in 0..$n {let mut c=[Some(1000);$n];c[i]=None;assert_eq!($m::$f(&c),None);}assert_eq!($m::$f(&[Some(u64::MAX);$n]),None);}};}
    strict!(q,bits,6);strict!(q,plan,2);strict!(q,words,3);strict!(q,check,7);strict!(q,threshold,5);strict!(q,shift2,5);strict!(q,advance,8);strict!(q,work,9);strict!(q,public,4);
    strict!(d,clear_step,4);strict!(d,clear,1);strict!(d,shift,5);strict!(d,compare,3);strict!(d,sub,5);strict!(d,finish,5);
}
#[test]
fn unknown_zero_product_nondominant_child_and_exact_arithmetic_boundaries() {
    assert_eq!(frame(&[(0,None)],&[]),None);assert_eq!(frame(&[],&[Some(1000),None]),None);
    assert_eq!(frame(&[(1,Some(u64::MAX-1)),(1,Some(1))],&[]),Some(u64::MAX));
    assert_eq!(frame(&[(1,Some(u64::MAX))],&[Some(1)]),None);assert_eq!(frame(&[(2,Some(u64::MAX))],&[]),None);
    assert_eq!(frame(&[(0,Some(u64::MAX))],&[Some(u64::MAX)]),Some(u64::MAX));
}
