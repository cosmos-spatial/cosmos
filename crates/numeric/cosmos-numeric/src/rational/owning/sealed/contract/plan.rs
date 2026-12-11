//! 具名不交输入创建调用的B/E与三个动态峰值规划。
use cosmos_foundation::{CancellationState,Result,checked::{checked_add,checked_sub,checked_mul,checked_usize_to_u64}};
use cosmos_memory::SharedControlLayout;
use crate::{IntegerRef,rational_normalization_capacity};
use super::{cost::creation_control_cost,super::super::workspace::normalization_layouts};
pub(super) type HP=(u64,u64,u64,u64);
/// 只适用两个完整传入片及state不交的具名夹具；不外推一般别名并集。
pub(super) fn publish_borrowed(n:&[u32],d:&[u32])->Result<u64> {
    let nl=n.len();let dl=d.len();let word=core::mem::size_of::<u32>();let state=core::mem::size_of::<CancellationState>();
    let n=checked!(checked_usize_to_u64(nl));let d=checked!(checked_usize_to_u64(dl));
    let word=checked!(checked_usize_to_u64(word));let state=checked!(checked_usize_to_u64(state));
    let total=checked!(checked_add(n,d));let bytes=checked!(checked_mul(total,word));let b=checked!(checked_add(bytes,state));Ok(b)
}
/// 真实布局字节与控制布局构成动态界；完整E和所有加减严格受检。
pub(super) fn publish_plan(n:&IntegerRef<'_>,d:&IntegerRef<'_>,borrowed:u64,shortfall:u64)->Result<HP> {
    let capacities=take!(rational_normalization_capacity(n,d));let (qn,qd,g,s)=capacities;
    let qnr=&qn;let qdr=&qd;let gr=&g;let sr=&s;
    let layouts=take!(normalization_layouts(qnr,qdr,gr,sr));let (out,scratch)=layouts;
    let out_ref=&out;let scratch_ref=&scratch;let out_bytes=out_ref.allocation_bytes();let scratch_bytes=scratch_ref.allocation_bytes();
    let control=take!(SharedControlLayout::<u32>::for_type());let control_ref=&control;let control_bytes=control_ref.allocation_bytes();
    let a=checked!(checked_add(out_bytes,scratch_bytes));let b=checked!(checked_add(out_bytes,out_bytes));let c=checked!(checked_add(out_bytes,control_bytes));
    let mut dynamic=a;let larger=b>dynamic;if larger {dynamic=b;}let larger=c>dynamic;if larger {dynamic=c;}
    let exit=take!(creation_control_cost());let initial=checked!(checked_add(borrowed,exit));let limit=checked!(checked_add(initial,dynamic));let reserved=checked!(checked_sub(limit,shortfall));
    let result=(borrowed,exit,reserved,limit);Ok(result)
}
