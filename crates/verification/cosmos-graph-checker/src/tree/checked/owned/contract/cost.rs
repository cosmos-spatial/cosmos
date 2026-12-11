//! 手工候选阶段的完整新父及真实旧支持；测试驱动断言/Vec不冒充生产预算。
use core::{cell::UnsafeCell,sync::atomic::{AtomicBool,Ordering}};
use cosmos_foundation::{CancellationState as State,CancellationToken as T,Error,ErrorCode,Result as R};
use cosmos_graph_schema::{SourceTreeLayout as L0,OwnedSourceTreeCandidateView as V};
use cosmos_index::U64KeySource as Src;
use cosmos_memory::{BufferLayout,SharedControlLayout,Building,Frozen,LoanBuffer};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger as Ledger,LedgerSnapshot as Snap};
type F=BudgetedBuffer<'static,u64,Frozen>;type B64=BudgetedBuffer<'static,u64,Building>;type B8=BudgetedBuffer<'static,u8,Building>;
type Loan=LoanBuffer<'static,u64>;type X=BufferLayout<u64>;type X8=BufferLayout<u8>;type XC=SharedControlLayout<u64>;
type FR=core::result::Result<F,(Error,B64)>;type Counts=(usize,usize);type Outcome=(R<Counts>,Snap,Snap);
const fn s<X>()->Option<u64>{let bytes=core::mem::size_of::<X>();if usize::BITS>64&&bytes>u64::MAX as usize{None}else{Some(bytes as u64)}}
const fn sum(terms:&[(u64,Option<u64>)])->Option<u64>{let mut at=0;let mut total=0_u64;while at<terms.len(){let value=match terms[at].1{Some(value)=>value,None=>return None};let part=match value.checked_mul(terms[at].0){Some(value)=>value,None=>return None};total=match total.checked_add(part){Some(value)=>value,None=>return None};at+=1;}Some(total)}
pub(super) const fn load()->Option<u64>{sum(&[(1,s::<&Ledger>()),(1,s::<&[u64]>()),(4,s::<Error>()),(2,s::<usize>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<u64>()),(1,s::<R<X>>()),(1,s::<X>()),(1,s::<R<B64>>()),(2,s::<B64>()),(1,s::<Loan>()),(1,s::<Option<&u64>>()),(1,s::<&u64>()),(3,s::<R<()>>()),(1,s::<FR>()),(1,s::<F>()),(1,s::<(Error,B64)>()),(1,s::<R<F>>()),(1,s::<bool>())])}
pub(super) const fn marks_layout()->Option<u64>{sum(&[(5,s::<u64>()),(3,s::<Error>()),(1,s::<R<L0>>()),(1,s::<L0>()),(2,s::<usize>()),(3,s::<Option<u64>>()),(3,s::<R<u64>>()),(1,s::<bool>()),(1,s::<R<usize>>()),(1,s::<R<X8>>())])}
pub(super) const fn marks()->Option<u64>{sum(&[(1,s::<&Ledger>()),(1,s::<u64>()),(1,s::<R<X8>>()),(1,s::<X8>()),(1,s::<R<B8>>()),(2,s::<Error>())])}
pub(super) const fn compare()->Option<u64>{sum(&[(2,s::<&[u64]>()),(3,s::<usize>()),(2,s::<Option<&u64>>()),(2,s::<&u64>()),(2,s::<u64>()),(3,s::<bool>()),(1,s::<R<()>>()),(2,s::<Error>())])}
pub(super) const fn ledger<K>()->Option<u64>{sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&[u64]>()),(1,s::<&State>()),(3,s::<bool>()),(20,s::<u64>()),(3,s::<usize>()),(3,s::<Error>()),(2,s::<Option<u64>>()),(1,s::<R<u64>>()),(1,s::<R<X>>()),(1,s::<X>()),(1,s::<R<X8>>()),(1,s::<X8>()),(1,s::<R<XC>>()),(1,s::<XC>()),(1,s::<R<Ledger>>())])}
pub(super) const fn key_host<K>()->Option<u64>{sum(&[(2,s::<&[u64]>()),(1,s::<&State>()),(1,s::<u64>()),(1,s::<bool>()),(1,s::<R<Src<'_,K>>>()),(1,s::<Src<'_,K>>()),(1,s::<&Src<'_,K>>()),(1,s::<R<Ledger>>()),(1,s::<Ledger>()),(1,s::<&Ledger>()),(1,s::<R<Counts>>()),(2,s::<Snap>()),(1,s::<R<()>>()),(1,s::<Outcome>()),(1,s::<R<Outcome>>()),(2,s::<Error>())])}
pub(super) const fn key_worker<K>()->Option<u64>{sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&[u64]>()),(1,s::<&Ledger>()),(1,s::<&State>()),(1,s::<R<F>>()),(1,s::<F>()),(1,s::<u64>()),(1,s::<R<B8>>()),(1,s::<B8>()),(1,s::<&F>()),(2,s::<R<Counts>>()),(2,s::<Error>())])}
pub(super) const fn key_work<K>()->Option<u64>{sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&F>()),(1,s::<&State>()),(1,s::<T<'_>>()),(1,s::<&[u64]>()),(1,s::<R<V<'_,'_,'_,K>>>()),(1,s::<V<'_,'_,'_,K>>()),(2,s::<&V<'_,'_,'_,K>>()),(3,s::<usize>()),(2,s::<&mut usize>()),(2,s::<R<bool>>()),(4,s::<bool>()),(1,s::<ErrorCode>()),(1,s::<Counts>()),(1,s::<R<Counts>>()),(3,s::<Error>())])}
pub(super) const fn drops()->Option<u64>{sum(&[(1,s::<F>()),(2,s::<B64>()),(1,s::<B8>()),(4,s::<()>())])}
pub(super) const fn query()->Option<u64>{sum(&[(2,s::<Error>()),(3,s::<R<u64>>()),(6,s::<u64>()),(1,s::<Option<u64>>())])}
pub(super) const fn combine_frame()->Option<u64>{sum(&[(7,s::<u64>()),(1,s::<bool>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())])}
pub(super) const fn parent<K>()->Option<u64>{sum(&[(1,load()),(1,marks_layout()),(1,marks()),(1,compare()),(1,ledger::<K>()),(1,key_host::<K>()),(1,key_worker::<K>()),(1,key_work::<K>()),(1,super::handoff_cost::parent::<K>()),(1,drops()),(1,query()),(1,combine_frame())])}
pub(super) const fn state()->Option<u64>{sum(&[(2,s::<&State>()),(1,s::<Option<&State>>()),(1,s::<T<'_>>()),(2,s::<&AtomicBool>()),(2,s::<bool>()),(3,s::<Ordering>()),(4,s::<()>()),(1,s::<&UnsafeCell<bool>>()),(2,s::<*mut bool>()),(3,s::<*mut u8>()),(2,s::<u8>())])}
pub(super) fn quote<K>()->R<u64>{
 let error=Error::new(ErrorCode::RepresentationCapacityExceeded);let mut numeric=cosmos_graph_schema::owned_source_tree_schema_control_cost::<K>();let schema=numeric?;
 numeric=crate::owned_source_tree_checker_control_cost::<K>();let checker=numeric?;numeric=crate::owned_source_tree_result_control_cost::<K>();let result=numeric?;numeric=cosmos_runtime::resource_entry_control_cost::<u64>();let entry=numeric?;
 let mut checked=const{parent::<K>()};numeric=checked.ok_or(error);let parent=numeric?;checked=const{state()};numeric=checked.ok_or(error);let support=numeric?;
 let combined=combine(schema,checker,result,entry,parent,support);combined
}
fn combine(schema:u64,checker:u64,result:u64,entry:u64,parent:u64,support:u64)->R<u64>{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);let mut child=schema;let mut larger=checker>child;if larger{child=checker;}larger=result>child;if larger{child=result;}larger=entry>child;if larger{child=entry;}larger=support>child;if larger{child=support;}let checked=parent.checked_add(child);let numeric=checked.ok_or(error);numeric}
#[cfg(test)]
#[path="cost_reference.rs"]mod contract;
