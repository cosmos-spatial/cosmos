//! 读取调用逐父完整槽；独立已有结果块进入本次B，机器栈另核。
use core::{cell::UnsafeCell,sync::atomic::{AtomicBool,Ordering}};
use cosmos_foundation::{CancellationState as State,CancellationToken as T,Error,ErrorCode,Result as R};
use cosmos_index::Position;
use cosmos_memory::SharedBuffer;
use cosmos_runtime::{ResourceLedger as Ledger,LedgerSnapshot as Snapshot};
use super::{Counts,Outcome,Plan};
use super::super::super::{OwnedSourceTreeResult as G,OwnedSourceTreeReader as RR,OwnedSourceTreeNodePosition as NP,OwnedSourceTreeNodeKind as NK};
const fn s<X>()->Option<u64>{let bytes=core::mem::size_of::<X>();if usize::BITS>64&&bytes>u64::MAX as usize{None}else{Some(bytes as u64)}}
const fn sum(terms:&[(u64,Option<u64>)])->Option<u64>{let mut i=0;let mut total=0_u64;while i<terms.len(){let value=match terms[i].1{Some(value)=>value,None=>return None};let part=match value.checked_mul(terms[i].0){Some(value)=>value,None=>return None};total=match total.checked_add(part){Some(value)=>value,None=>return None};i+=1;}Some(total)}

pub(super) const fn host<K>()->Option<u64>{sum(&[(1,s::<&G<K>>()),(1,s::<&[u64]>()),(1,s::<&State>()),(5,s::<u64>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),(1,s::<R<Plan>>()),(1,s::<Plan>()),(1,s::<R<Ledger>>()),(1,s::<Ledger>()),(1,s::<&Ledger>()),(1,s::<R<Counts>>()),(2,s::<R<Outcome>>()),(2,s::<Error>())])}
pub(super) const fn plan<K>()->Option<u64>{sum(&[(1,s::<&G<K>>()),(1,s::<&[u64]>()),(1,s::<&State>()),(15,s::<u64>()),(1,s::<&SharedBuffer<u64>>()),(4,s::<usize>()),(2,s::<Option<u64>>()),(1,s::<R<u64>>()),(1,s::<Plan>()),(1,s::<R<Plan>>()),(3,s::<Error>())])}
pub(super) const fn worker<K>()->Option<u64>{sum(&[(2,s::<&G<K>>()),(1,s::<&[u64]>()),(1,s::<T<'_>>()),(1,s::<R<G<K>>>()),(1,s::<G<K>>()),(2,s::<R<Counts>>()),(2,s::<Error>())])}
pub(super) const fn readers<K>()->Option<u64>{sum(&[(2,s::<&G<K>>()),(1,s::<&[u64]>()),(1,s::<T<'_>>()),(2,s::<R<RR<'_,K>>>()),(2,s::<RR<'_,K>>()),(2,s::<&RR<'_,K>>()),(2,s::<R<()>>()),(2,s::<R<Counts>>()),(2,s::<Error>())])}
pub(super) const fn identity<K>()->Option<u64>{sum(&[(2,s::<&RR<'_,K>>()),(1,s::<R<usize>>()),(1,s::<usize>()),(3,s::<bool>()),(1,s::<R<NP<'_,'_,K>>>()),(1,s::<NP<'_,'_,K>>()),(1,s::<R<NK<'_,'_,K>>>()),(1,s::<R<Position<'_,K>>>()),(1,s::<Position<'_,K>>()),(1,s::<R<u64>>()),(2,s::<ErrorCode>()),(4,s::<Error>()),(1,s::<R<()>>())])}
pub(super) const fn sources<K>()->Option<u64>{sum(&[(1,s::<&RR<'_,K>>()),(1,s::<&[u64]>()),(1,s::<T<'_>>()),(3,s::<u64>()),(2,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<&mut usize>()),(1,s::<R<bool>>()),(2,s::<bool>()),(1,s::<R<()>>()),(2,s::<Error>())])}
pub(super) const fn source_step<K>()->Option<u64>{sum(&[(1,s::<&RR<'_,K>>()),(1,s::<&[u64]>()),(1,s::<&mut usize>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),(5,s::<usize>()),(5,s::<bool>()),(1,s::<Option<u64>>()),(4,s::<u64>()),(1,s::<R<Position<'_,K>>>()),(1,s::<Position<'_,K>>()),(1,s::<R<u64>>()),(1,s::<Option<&u64>>()),(1,s::<&u64>()),(1,s::<R<bool>>()),(2,s::<Error>())])}
pub(super) const fn nodes<K>()->Option<u64>{sum(&[(1,s::<&RR<'_,K>>()),(1,s::<&[u64]>()),(1,s::<T<'_>>()),(1,s::<R<usize>>()),(2,s::<usize>()),(2,s::<u64>()),(1,s::<&mut usize>()),(2,s::<&mut u64>()),(1,s::<R<bool>>()),(1,s::<bool>()),(1,s::<Counts>()),(1,s::<R<Counts>>()),(2,s::<Error>())])}
pub(super) const fn node_step<K>()->Option<u64>{sum(&[(1,s::<&RR<'_,K>>()),(1,s::<&[u64]>()),(7,s::<usize>()),(1,s::<&mut usize>()),(2,s::<&mut u64>()),(1,s::<T<'_>>()),(2,s::<R<()>>()),(5,s::<bool>()),(1,s::<R<NP<'_,'_,K>>>()),(3,s::<NP<'_,'_,K>>()),(1,s::<R<NK<'_,'_,K>>>()),(1,s::<NK<'_,'_,K>>()),(1,s::<Position<'_,K>>()),(1,s::<R<bool>>()),(2,s::<Error>())])}
pub(super) const fn leaf<K>()->Option<u64>{sum(&[(1,s::<&RR<'_,K>>()),(1,s::<&[u64]>()),(1,s::<Position<'_,K>>()),(3,s::<u64>()),(2,s::<usize>()),(1,s::<R<u64>>()),(1,s::<Option<usize>>()),(1,s::<Option<&u64>>()),(1,s::<&u64>()),(1,s::<bool>()),(1,s::<R<()>>()),(2,s::<Error>())])}
pub(super) const fn finish()->Option<u64>{sum(&[(2,s::<R<Counts>>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(2,s::<R<()>>()),(4,s::<Error>()),(1,s::<Counts>()),(1,s::<Snapshot>()),(1,s::<Outcome>()),(1,s::<R<Outcome>>())])}
pub(super) const fn drop_shared<K>()->Option<u64>{sum(&[(1,s::<G<K>>()),(1,s::<()>())])}
pub(super) const fn observe()->Option<u64>{sum(&[(1,s::<T<'_>>()),(1,s::<bool>()),(3,s::<Error>()),(1,s::<R<()>>())])}
pub(super) const fn query()->Option<u64>{sum(&[(2,s::<Error>()),(3,s::<R<u64>>()),(5,s::<u64>()),(1,s::<Option<u64>>())])}
pub(super) const fn combine_frame()->Option<u64>{sum(&[(6,s::<u64>()),(1,s::<bool>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())])}
pub(super) const fn state_support()->Option<u64>{sum(&[(2,s::<&State>()),(1,s::<Option<&State>>()),(1,s::<T<'_>>()),(2,s::<&AtomicBool>()),(2,s::<bool>()),(3,s::<Ordering>()),(4,s::<()>()),(1,s::<&UnsafeCell<bool>>()),(2,s::<*mut bool>()),(3,s::<*mut u8>()),(2,s::<u8>())])}
pub(super) const fn parent<K>()->Option<u64>{sum(&[(1,host::<K>()),(1,plan::<K>()),(1,worker::<K>()),(1,readers::<K>()),(1,identity::<K>()),(1,sources::<K>()),(1,source_step::<K>()),(1,nodes::<K>()),(1,node_step::<K>()),(1,leaf::<K>()),(1,drop_shared::<K>()),(1,finish()),(1,observe()),(1,query()),(1,combine_frame())])}
/// 真实读取、共享与账目三链逐一执行，State支持完整消费；O(1)，无申请。
pub(super) fn read_cost<K>()->R<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=crate::owned_source_tree_read_control_cost::<K>();let read=numeric?;
 numeric=crate::owned_source_tree_result_control_cost::<K>();let result=numeric?;
 numeric=cosmos_runtime::resource_entry_control_cost::<u64>();let entry=numeric?;
 let mut checked=const{parent::<K>()};numeric=checked.ok_or(size_error);let parent=numeric?;
 checked=const{state_support()};numeric=checked.ok_or(size_error);let support=numeric?;
 let combined=combine(read,result,entry,parent,support);combined
}
pub(super) fn combine(read:u64,result:u64,entry:u64,parent:u64,support:u64)->R<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let mut child=read;
 let mut larger=result>child;if larger{child=result;}larger=entry>child;if larger{child=entry;}
 larger=support>child;if larger{child=support;}
 let checked=parent.checked_add(child);let numeric=checked.ok_or(size_error);numeric
}
#[cfg(test)]
#[path="read_cost_reference.rs"]
mod contract;
