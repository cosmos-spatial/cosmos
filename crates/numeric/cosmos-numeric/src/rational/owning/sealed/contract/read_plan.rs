//! 纯读取调用输入覆盖真实handle/payload/control；不沿用创建账目。
use cosmos_foundation::{CancellationState,Result,checked::{checked_add,checked_sub,checked_mul,checked_usize_to_u64}};
use super::{super::Rational,plan::HP,cost::read_control_cost};
pub(super) fn read_borrowed_bytes(value:&Rational,n:&[u32],d:&[u32],include_handle:bool)->Result<u64> {
    let owner=&value.owner;let payload=owner.payload_allocation_bytes();let owner=&value.owner;let control=owner.control_allocation_bytes();
    let nl=n.len();let dl=d.len();let h=core::mem::size_of::<Rational>();let s=core::mem::size_of::<CancellationState>();let w=core::mem::size_of::<u32>();
    let n=checked!(checked_usize_to_u64(nl));let d=checked!(checked_usize_to_u64(dl));let h=checked!(checked_usize_to_u64(h));let s=checked!(checked_usize_to_u64(s));let w=checked!(checked_usize_to_u64(w));
    let handle=if include_handle {h}else{0};let count=checked!(checked_add(n,d));let bytes=checked!(checked_mul(count,w));
    let b=checked!(checked_add(handle,payload));let b=checked!(checked_add(b,control));let b=checked!(checked_add(b,bytes));let b=checked!(checked_add(b,s));Ok(b)
}
pub(super) fn read_plan(borrowed:u64,shortfall:u64)->Result<HP> {
    let exit=take!(read_control_cost());let limit=checked!(checked_add(borrowed,exit));let reserved=checked!(checked_sub(limit,shortfall));let plan=(borrowed,exit,reserved,limit);Ok(plan)
}
