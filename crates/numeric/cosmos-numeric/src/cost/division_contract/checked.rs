//! 十六必需来源、十四父child及严格乘加边界。
use super::super::{division as d,division_query as q,arithmetic::frame};
#[test]
fn sixteen_sources_and_every_parent_child_are_strict() {
for index in 0..16 {let mut leaf=q::inputs(); match index {0=>leaf.old.numeric=None,1=>leaf.old.error=None,2=>leaf.old.bit=None,3=>leaf.old.binary=None,4=>leaf.old.capacity=None,5=>leaf.old.max=None,6=>leaf.old.limb=None,7=>leaf.old.len=None,8=>leaf.old.get_mut=None,9=>leaf.old.range_to=None,10=>leaf.old.observe=None,11=>leaf.old.read=None,12=>leaf.old.construct=None,13=>leaf.old.limbs=None,14=>leaf.ceil=None,15=>leaf.to_usize=None,_=>unreachable!()} assert_eq!(q::compute(&leaf),None,"来源={index}");}
for i in 0..5 {let mut c=[Some(1000);5];c[i]=None;assert_eq!(d::bits(&c),None,"bits child={i}");} assert_eq!(d::bits(&[Some(u64::MAX);5]),None);
for i in 0..2 {let mut c=[Some(1000);2];c[i]=None;assert_eq!(d::plan(&c),None,"plan child={i}");} assert_eq!(d::plan(&[Some(u64::MAX);2]),None);
for i in 0..7 {let mut c=[Some(1000);7];c[i]=None;assert_eq!(d::preflight(&c),None,"preflight child={i}");} assert_eq!(d::preflight(&[Some(u64::MAX);7]),None);
for i in 0..3 {let mut c=[Some(1000);3];c[i]=None;assert_eq!(d::words(&c),None,"words child={i}");} assert_eq!(d::words(&[Some(u64::MAX);3]),None);
for i in 0..4 {let mut c=[Some(1000);4];c[i]=None;assert_eq!(d::clear_step(&c),None,"clear_step child={i}");} assert_eq!(d::clear_step(&[Some(u64::MAX);4]),None);
for i in 0..1 {let mut c=[Some(1000);1];c[i]=None;assert_eq!(d::clear(&c),None,"clear child={i}");} assert_eq!(d::clear(&[Some(u64::MAX);1]),None);
for i in 0..5 {let mut c=[Some(1000);5];c[i]=None;assert_eq!(d::shift(&c),None,"shift child={i}");} assert_eq!(d::shift(&[Some(u64::MAX);5]),None);
for i in 0..3 {let mut c=[Some(1000);3];c[i]=None;assert_eq!(d::compare(&c),None,"compare child={i}");} assert_eq!(d::compare(&[Some(u64::MAX);3]),None);
for i in 0..5 {let mut c=[Some(1000);5];c[i]=None;assert_eq!(d::sub(&c),None,"sub child={i}");} assert_eq!(d::sub(&[Some(u64::MAX);5]),None);
for i in 0..5 {let mut c=[Some(1000);5];c[i]=None;assert_eq!(d::advance(&c),None,"advance child={i}");} assert_eq!(d::advance(&[Some(u64::MAX);5]),None);
for i in 0..4 {let mut c=[Some(1000);4];c[i]=None;assert_eq!(d::qbit(&c),None,"qbit child={i}");} assert_eq!(d::qbit(&[Some(u64::MAX);4]),None);
for i in 0..6 {let mut c=[Some(1000);6];c[i]=None;assert_eq!(d::word(&c),None,"word child={i}");} assert_eq!(d::word(&[Some(u64::MAX);6]),None);
for i in 0..6 {let mut c=[Some(1000);6];c[i]=None;assert_eq!(d::prefix(&c),None,"prefix child={i}");} assert_eq!(d::prefix(&[Some(u64::MAX);6]),None);
for i in 0..12 {let mut c=[Some(1000);12];c[i]=None;assert_eq!(d::work(&c),None,"work child={i}");} assert_eq!(d::work(&[Some(u64::MAX);12]),None);
for i in 0..5 {let mut c=[Some(1000);5];c[i]=None;assert_eq!(d::finish(&c),None,"finish child={i}");} assert_eq!(d::finish(&[Some(u64::MAX);5]),None);
for i in 0..4 {let mut c=[Some(1000);4];c[i]=None;assert_eq!(d::public(&c),None,"public child={i}");} assert_eq!(d::public(&[Some(u64::MAX);4]),None);
}
#[test]
fn checked_frame_limits_and_non_dominant_unknown() {assert_eq!(frame(&[(0,None)],&[]),None);assert_eq!(frame(&[],&[Some(1000),None]),None);assert_eq!(frame(&[(1,Some(u64::MAX-1)),(1,Some(1))],&[]),Some(u64::MAX));assert_eq!(frame(&[(1,Some(u64::MAX))],&[Some(1)]),None);assert_eq!(frame(&[(2,Some(u64::MAX))],&[]),None);assert_eq!(frame(&[(0,Some(u64::MAX))],&[Some(u64::MAX)]),Some(u64::MAX));}
