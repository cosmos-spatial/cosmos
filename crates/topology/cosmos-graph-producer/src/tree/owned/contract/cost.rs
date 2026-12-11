//! 复制阶段宿主的完整保留槽；真实子查询与State标准链独立消费。
use cosmos_foundation::{CancellationState as State,CancellationToken as T,Error,ErrorCode,Result as R};
use cosmos_graph_schema::{SourceTreeLayout as L0,OwnedSourceTreeLayout as L,SourceTreeCandidateView as V};
use cosmos_index::U64KeySource as Src;
use cosmos_memory::{BufferLayout,Building,Frozen,LoanBuffer};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger as Ledger,LedgerSnapshot};
type F=BudgetedBuffer<'static,u64,Frozen>;type B=BudgetedBuffer<'static,u64,Building>;type Loan=LoanBuffer<'static,u64>;
type X=BufferLayout<u64>;type FR=core::result::Result<F,(Error,B)>;type Counts=(usize,usize);type Outcome=(R<Counts>,LedgerSnapshot,LedgerSnapshot);
const fn s<X>()->Option<u64>{Some(core::mem::size_of::<X>() as u64)}
const fn sum(terms:&[(u64,Option<u64>)])->Option<u64>{let mut i=0;let mut total=0_u64;while i<terms.len(){let value=match terms[i].1{Some(v)=>v,None=>return None};let part=match value.checked_mul(terms[i].0){Some(v)=>v,None=>return None};total=match total.checked_add(part){Some(v)=>v,None=>return None};i+=1;}Some(total)}
/// host、temp、work、prefix、drop及真实query/combine每父完整槽保守和。
pub(super) const fn host<K>()->Option<u64>{sum(&[(2,s::<&[u64]>()),(1,s::<&State>()),(1,s::<bool>()),(1,s::<T<'_>>()),(2,s::<R<()>>()),(3,s::<Error>()),(1,s::<R<Src<'_,K>>>()),(1,s::<Src<'_,K>>()),
 (15,s::<u64>()),(3,s::<usize>()),(1,s::<R<L0>>()),(1,s::<L0>()),(1,s::<R<L>>()),(1,s::<L>()),(2,s::<X>()),(1,s::<R<u64>>()),(2,s::<Option<u64>>()),
 (1,s::<R<Ledger>>()),(1,s::<Ledger>()),(1,s::<&Src<'_,K>>()),(1,s::<&Ledger>()),(1,s::<R<Counts>>()),(2,s::<LedgerSnapshot>()),(1,s::<Outcome>()),(1,s::<R<Outcome>>())])}
pub(super) const fn worker<K>()->Option<u64>{sum(&[(1,s::<&Src<'_,K>>()),(1,s::<L0>()),(1,s::<X>()),(1,s::<&Ledger>()),(1,s::<&[u64]>()),(1,s::<&State>()),(1,s::<T<'_>>()),(1,s::<R<F>>()),(1,s::<F>()),(1,s::<R<B>>()),(1,s::<B>()),(1,s::<&F>()),(1,s::<&mut B>()),(2,s::<R<Counts>>()),(2,s::<Error>())])}
pub(super) const fn temp<K>()->Option<u64>{sum(&[(1,s::<&Src<'_,K>>()),(1,s::<L0>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(1,s::<X>()),(1,s::<R<B>>()),(2,s::<B>()),(1,s::<Loan>()),(1,s::<&mut Loan>()),(1,s::<R<()>>()),(1,s::<usize>()),(1,s::<FR>()),(1,s::<F>()),(1,s::<(Error,B)>()),(3,s::<Error>()),(1,s::<R<F>>())])}
pub(super) const fn work<K>()->Option<u64>{sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&F>()),(1,s::<&mut B>()),(1,s::<&[u64]>()),(1,s::<&State>()),(1,s::<T<'_>>()),(1,s::<u64>()),(1,s::<R<L>>()),(1,s::<L>()),(4,s::<usize>()),(1,s::<&[u64]>()),(1,s::<R<V<'_,'_,'_,K>>>()),(1,s::<V<'_,'_,'_,K>>()),(2,s::<&V<'_,'_,'_,K>>()),(1,s::<Loan>()),(2,s::<&mut Loan>()),(2,s::<R<bool>>()),(4,s::<bool>()),(2,s::<R<()>>()),(1,s::<ErrorCode>()),(1,s::<Counts>()),(1,s::<R<Counts>>()),(3,s::<Error>())])}
pub(super) const fn prefix()->Option<u64>{sum(&[(2,s::<&[u64]>()),(3,s::<usize>()),(2,s::<Option<&u64>>()),(2,s::<&u64>()),(2,s::<u64>()),(3,s::<bool>()),(1,s::<R<()>>()),(2,s::<Error>())])}
pub(super) const fn drops_observe()->Option<u64>{sum(&[(1,s::<F>()),(2,s::<B>()),(3,s::<()>()),(1,s::<T<'_>>()),(1,s::<bool>()),(1,s::<R<()>>()),(3,s::<Error>())])}
pub(super) const fn query_combine()->Option<u64>{sum(&[(5,s::<Error>()),(5,s::<R<u64>>()),(11,s::<u64>()),(2,s::<Option<u64>>()),(1,s::<bool>())])}
pub(super) const fn parent<K>()->Option<u64>{sum(&[(1,host::<K>()),(1,worker::<K>()),(1,temp::<K>()),(1,work::<K>()),(1,prefix()),(1,drops_observe()),(1,query_combine())])}
pub(super) const fn state()->Option<u64>{use core::{cell::UnsafeCell,sync::atomic::{AtomicBool,Ordering}};sum(&[(2,s::<&State>()),(1,s::<Option<&State>>()),(1,s::<T<'_>>()),(2,s::<&AtomicBool>()),(2,s::<bool>()),(3,s::<Ordering>()),(4,s::<()>()),(1,s::<&UnsafeCell<bool>>()),(2,s::<*mut bool>()),(3,s::<*mut u8>()),(2,s::<u8>())])}
pub(super) fn quote<K>()->R<u64>{
 let error=Error::new(ErrorCode::RepresentationCapacityExceeded);let mut numeric=cosmos_graph_schema::owned_source_tree_schema_control_cost::<K>();let schema=numeric?;
 numeric=crate::owned_source_tree_producer_control_cost::<K>();let producer=numeric?;numeric=cosmos_runtime::resource_entry_control_cost::<u64>();let entry=numeric?;
 let mut checked=const{parent::<K>()};numeric=checked.ok_or(error);let parent=numeric?;checked=const{state()};numeric=checked.ok_or(error);let support=numeric?;
 let combined=combine(schema,producer,entry,parent,support);combined
}
fn combine(schema:u64,producer:u64,entry:u64,parent:u64,support:u64)->R<u64>{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);let mut child=schema;let mut larger=producer>child;if larger{child=producer;}larger=entry>child;if larger{child=entry;}larger=support>child;if larger{child=support;}let checked=parent.checked_add(child);let numeric=checked.ok_or(error);numeric}
#[test]
fn actual_stage_strict_unknown_and_overflow(){assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(combine(0,0,0,u64::MAX,1),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));}

#[cfg(test)]
#[path="cost_reference.rs"]mod contract;
