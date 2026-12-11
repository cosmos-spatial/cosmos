//! 共享读取取消的新增完整父；普通读取报价只作为真实子链支持。
use cosmos_foundation::{CancellationState as State,CancellationToken as T,Error,ErrorCode,Result as R};
use cosmos_index::Position;
use cosmos_runtime::{ResourceLedger as Ledger,LedgerSnapshot as Snap};
use super::{Outcome,Plan,G};
use super::super::super::super::{OwnedSourceTreeReader as RR,OwnedSourceTreeNodePosition as NP,OwnedSourceTreeNodeKind as NK};
const fn s<X>()->Option<u64>{let n=core::mem::size_of::<X>();if usize::BITS>64&&n>u64::MAX as usize{None}else{Some(n as u64)}}
const fn sum(terms:&[(u64,Option<u64>)])->Option<u64>{let mut i=0;let mut total=0_u64;while i<terms.len(){let v=match terms[i].1{Some(v)=>v,None=>return None};let p=match v.checked_mul(terms[i].0){Some(v)=>v,None=>return None};total=match total.checked_add(p){Some(v)=>v,None=>return None};i+=1;}Some(total)}
pub(super) const fn host<K>()->Option<u64>{sum(&[(1,s::<&G<K>>()),(1,s::<&[u64]>()),(1,s::<&State>()),(1,s::<R<Plan>>()),(1,s::<Plan>()),(4,s::<u64>()),(1,s::<R<Ledger>>()),(1,s::<Ledger>()),(1,s::<&Ledger>()),(2,s::<R<()>>()),(2,s::<Snap>()),(1,s::<Outcome>()),(1,s::<R<Outcome>>()),(2,s::<Error>())])}
pub(super) const fn plan<K>()->Option<u64>{sum(&[(1,s::<&G<K>>()),(1,s::<&[u64]>()),(1,s::<&State>()),(3,s::<Error>()),(1,s::<R<Plan>>()),(2,s::<Plan>()),(8,s::<u64>()),(2,s::<R<u64>>()),(1,s::<Option<u64>>()),(1,s::<R<Plan>>())])}
pub(super) const fn worker<K>()->Option<u64>{sum(&[(2,s::<&G<K>>()),(1,s::<&[u64]>()),(1,s::<&State>()),(1,s::<R<G<K>>>()),(1,s::<G<K>>()),(2,s::<R<()>>()),(2,s::<Error>())])}
pub(super) const fn readers<K>()->Option<u64>{sum(&[(2,s::<&G<K>>()),(1,s::<&[u64]>()),(1,s::<&State>()),(1,s::<T<'_>>()),(2,s::<R<RR<'_,K>>>()),(2,s::<RR<'_,K>>()),(2,s::<&RR<'_,K>>()),(1,s::<R<NP<'_,'_,K>>>()),(1,s::<NP<'_,'_,K>>()),(2,s::<R<NK<'_,'_,K>>>()),(1,s::<NK<'_,'_,K>>()),(1,s::<&NK<'_,'_,K>>()),(1,s::<R<Position<'_,K>>>()),(1,s::<Position<'_,K>>()),(1,s::<R<u64>>()),(3,s::<ErrorCode>()),(5,s::<Error>()),(3,s::<usize>()),(2,s::<&mut usize>()),(2,s::<R<bool>>()),(8,s::<bool>()),(1,s::<R<()>>())])}
pub(super) const fn drops<K>()->Option<u64>{sum(&[(1,s::<G<K>>()),(1,s::<()>())])}
pub(super) const fn query()->Option<u64>{sum(&[(3,s::<Error>()),(3,s::<R<u64>>()),(2,s::<u64>()),(1,s::<Option<u64>>())])}
pub(super) const fn combine_frame()->Option<u64>{sum(&[(2,s::<u64>()),(3,s::<Error>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>())])}
pub(super) const fn parent<K>()->Option<u64>{sum(&[(1,host::<K>()),(1,plan::<K>()),(1,worker::<K>()),(1,readers::<K>()),(1,drops::<K>()),(1,query()),(1,combine_frame())])}
pub(super) fn quote<K>()->R<u64>{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);let mut numeric=super::super::cost::read_cost::<K>();let read=numeric?;let checked=const{parent::<K>()};numeric=checked.ok_or(error);let parent=numeric?;let combined=combine(read,parent);combined}
fn combine(read:u64,parent:u64)->R<u64>{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);let checked=read.checked_add(parent);let numeric=checked.ok_or(error);numeric}
#[path="read_cancel_reference.rs"]mod contract;
