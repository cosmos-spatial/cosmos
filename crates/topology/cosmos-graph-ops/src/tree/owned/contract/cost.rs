//! 发布宿主逐父完整槽及实际子查询，不沿用旧两owner宿主包络。
use core::{cell::UnsafeCell,sync::atomic::{AtomicBool,Ordering}};
use cosmos_foundation::{CancellationState as State,CancellationToken as T,Error,ErrorCode,Result as R};
use cosmos_index::U64KeySource as Src;
use cosmos_graph_schema::{SourceTreeLayout as L0,OwnedSourceTreeLayout as L};
use cosmos_graph_checker::{OwnedSourceTreeResult as G,PreparedOwnedSourceTree as P};
use cosmos_memory::{BufferLayout,SharedControlLayout as Xc};
use cosmos_runtime::{ResourceLedger as Ledger,LedgerSnapshot as Snapshot};
use super::{host::PublishOutcome,plan::HostPlan};
use super::super::plan::OwnedPlan;
type X=BufferLayout<u64>;
type X8=BufferLayout<u8>;
type GFR<'l,K>=core::result::Result<G<K>,(Error,P<'l,K>)>;

/// 普通宿主：参数、Source、四计划标量、ledger和完整worker/finish返回。
pub(super) const fn host<K>()->Option<u64>{sum(&[(1,s::<&[u64]>()),(1,s::<&State>()),(5,s::<u64>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),
 (1,s::<R<Src<'_,K>>>()),(1,s::<Src<'_,K>>()),(1,s::<&Src<'_,K>>()),(1,s::<R<HostPlan>>()),(1,s::<HostPlan>()),
 (1,s::<R<Ledger>>()),(1,s::<Ledger>()),(1,s::<&Ledger>()),(1,s::<R<P<'_,K>>>()),(2,s::<R<PublishOutcome<K>>>()),(2,s::<Error>())])}
/// 规划：全部规模、B/E/R/L、四D与峰值/比较槽，完整布局及查询返回。
pub(super) const fn plan<K>()->Option<u64>{sum(&[(1,s::<&[u64]>()),(1,s::<&Src<'_,K>>()),(18,s::<u64>()),(3,s::<usize>()),(3,s::<Error>()),
 (1,s::<R<u64>>()),(1,s::<Option<u64>>()),(1,s::<R<OwnedPlan>>()),(1,s::<OwnedPlan>()),(1,s::<L0>()),(1,s::<L>()),(1,s::<X8>()),
 (1,s::<&L0>()),(1,s::<&L>()),(1,s::<&X8>()),(2,s::<X>()),(2,s::<&X>()),(1,s::<R<Xc<u64>>>()),(1,s::<Xc<u64>>()),(1,s::<&Xc<u64>>()),
 (1,s::<bool>()),(1,s::<HostPlan>()),(1,s::<R<HostPlan>>())])}
pub(super) const fn finish<K>()->Option<u64>{sum(&[(1,s::<R<P<'_,K>>>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(2,s::<P<'_,K>>()),
 (1,s::<GFR<'_,K>>()),(1,s::<G<K>>()),(1,s::<(Error,P<'_,K>)>()),(4,s::<Error>()),(1,s::<R<G<K>>>()),(1,s::<&R<G<K>>>()),
 (1,s::<R<()>>()),(1,s::<Snapshot>()),(1,s::<PublishOutcome<K>>()),(1,s::<R<PublishOutcome<K>>>())])}
pub(super) const fn observe()->Option<u64>{sum(&[(1,s::<T<'_>>()),(1,s::<bool>()),(3,s::<Error>()),(1,s::<R<()>>())])}
pub(super) const fn drops<K>()->Option<u64>{sum(&[(1,s::<Src<'_,K>>()),(1,s::<P<'_,K>>()),(2,s::<()>())])}
/// State.token/request_cancel 的真实完整局部标准原子链，仅源码对象报价。
pub(super) const fn state_support()->Option<u64>{sum(&[
 (1,s::<&State>()),(1,s::<Option<&State>>()),(1,s::<T<'_>>()),
 (1,s::<&State>()),(2,s::<&AtomicBool>()),(2,s::<bool>()),(3,s::<Ordering>()),(4,s::<()>()),
 (1,s::<&UnsafeCell<bool>>()),(2,s::<*mut bool>()),(3,s::<*mut u8>()),(2,s::<u8>())])}
pub(super) const fn query()->Option<u64>{sum(&[(2,s::<Error>()),(3,s::<R<u64>>()),(5,s::<u64>()),(1,s::<Option<u64>>())])}
pub(super) const fn combine_frame()->Option<u64>{sum(&[(6,s::<u64>()),(1,s::<bool>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())])}
pub(super) const fn parent<K>()->Option<u64>{sum(&[(1,host::<K>()),(1,plan::<K>()),(1,finish::<K>()),(1,observe()),(1,drops::<K>()),(1,query()),(1,combine_frame())])}
/// 完整发布E：实际调用三条必需链，并严格消费State支持与全部自身查询槽。
pub(super) fn publish_cost<K>()->R<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=crate::owned_source_tree_operation_control_cost::<K>();let operation=numeric?;
 numeric=cosmos_graph_schema::owned_source_tree_schema_control_cost::<K>();let schema=numeric?;
 numeric=cosmos_runtime::resource_entry_control_cost::<u64>();let entry=numeric?;
 let mut checked=const{parent::<K>()};numeric=checked.ok_or(size_error);let parent=numeric?;
 checked=const{state_support()};numeric=checked.ok_or(size_error);let support=numeric?;
 let combined=combine(operation,schema,entry,parent,support);combined
}
pub(super) fn combine(operation:u64,schema:u64,entry:u64,parent:u64,support:u64)->R<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut child=operation;let mut larger=schema>child;if larger{child=schema;}
 larger=entry>child;if larger{child=entry;}larger=support>child;if larger{child=support;}
 let checked=parent.checked_add(child);let numeric=checked.ok_or(size_error);numeric
}

const fn s<X>()->Option<u64>{let bytes=core::mem::size_of::<X>();if usize::BITS>64&&bytes>u64::MAX as usize{None}else{Some(bytes as u64)}}
const fn sum(terms:&[(u64,Option<u64>)])->Option<u64>{let mut i=0;let mut total=0_u64;while i<terms.len(){let value=match terms[i].1{Some(value)=>value,None=>return None};let part=match value.checked_mul(terms[i].0){Some(value)=>value,None=>return None};total=match total.checked_add(part){Some(value)=>value,None=>return None};i+=1;}Some(total)}

#[cfg(test)]
#[path="cost_reference.rs"]
mod contract;
