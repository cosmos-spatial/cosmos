//! 已独立拥有的规范重借进入真实比较/平方消费者；新账目含完整真实输入。
use cosmos_foundation::{CancellationState,CancellationToken,Result,checked::{checked_add,checked_sub,checked_usize_to_u64}};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{ResourceLedger,LedgerSnapshot};
use crate::{RationalRef,NaturalCapacity,SquareClassification,rational_compare_capacity,rational_square_capacity,common::observe};
use super::{super::Rational,cost::integration_control_cost,read_finish::finish_scalar,integration_workspace::*};
pub(super) type IT=(core::cmp::Ordering,SquareClassification);
pub(super) type IO=(Result<IT>,LedgerSnapshot);
fn integration_borrowed(value:&Rational)->Result<u64> {
    let owner=&value.owner;let payload=owner.payload_allocation_bytes();let owner=&value.owner;let control=owner.control_allocation_bytes();
    let h=core::mem::size_of::<Rational>();let s=core::mem::size_of::<CancellationState>();let h=checked!(checked_usize_to_u64(h));let s=checked!(checked_usize_to_u64(s));
    let b=checked!(checked_add(h,payload));let b=checked!(checked_add(b,control));let b=checked!(checked_add(b,s));Ok(b)
}
fn run_integrated(input:&RationalRef<'_,'_>,left:&NaturalCapacity,right:&NaturalCapacity,root:&NaturalCapacity,remainder:&NaturalCapacity,threshold:&NaturalCapacity,
    comparison:BufferLayout<u32>,square:BufferLayout<u32>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<IT> {
    let compared=take!(compare_owned_value(input,left,right,comparison,ledger,token));let classified=take!(square_owned_value(input,root,remainder,threshold,square,ledger,token));let out=(compared,classified);Ok(out)
}
pub(super) fn integration_host(value:&Rational,state:&CancellationState,shortfall:u64)->Result<IO> {
    let token=state.token();take!(observe(token));let input=take!(value.as_ref(token));let input_ref=&input;
    let comparison=take!(rational_compare_capacity(input_ref,input_ref));let (left,right)=comparison;let left_ref=&left;let right_ref=&right;
    let square=take!(rational_square_capacity(input_ref));let (root,remainder,threshold)=square;let root_ref=&root;let remainder_ref=&remainder;let threshold_ref=&threshold;
    let comparison=take!(comparison_workspace_layout(left_ref,right_ref));let square=take!(square_workspace_layout(root_ref,remainder_ref,threshold_ref));
    let comparison_ref=&comparison;let square_ref=&square;let dc=comparison_ref.allocation_bytes();let ds=square_ref.allocation_bytes();let larger=dc>ds;let dynamic=if larger {dc}else{ds};
    let borrowed=take!(integration_borrowed(value));let exit=take!(integration_control_cost());let initial=checked!(checked_add(borrowed,exit));let limit=checked!(checked_add(initial,dynamic));let reserved=checked!(checked_sub(limit,shortfall));
    let ledger=take!(ResourceLedger::new(borrowed,exit,reserved,limit));let ledger_ref=&ledger;
    let business=run_integrated(input_ref,left_ref,right_ref,root_ref,remainder_ref,threshold_ref,comparison,square,ledger_ref,token);drop(input);
    let out=take!(finish_scalar(business,ledger_ref,token));Ok(out)
}
