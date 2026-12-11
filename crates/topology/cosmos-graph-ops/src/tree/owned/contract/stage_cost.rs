//! 阶段规划、拥有式worker及外层收口逐父计价；保护普通生产报价。
use cosmos_foundation::{CancellationState as State,CancellationToken as T,Error,Result as R};
use cosmos_graph_checker::{CheckedOwnedSourceTree as C,PreparedOwnedSourceTree as P,OwnedSourceTreeResult as G};
use cosmos_graph_schema::{SourceTreeLayout as L0,OwnedSourceTreeLayout as L};
use cosmos_index::U64KeySource as Src;
use cosmos_memory::{Building,Frozen,BufferLayout,LoanBuffer};
use cosmos_runtime::{ResourceLedger as Ledger,BudgetedBuffer,LedgerSnapshot as Snap};
use super::{K,Outcome,FreezeOutcome};
use super::super::super::failure::{TreeFailureNote as Note,TreeResult as N};
use super::super::plan::HostPlan;
use super::super::super::plan::OwnedPlan;
type F=BudgetedBuffer<'static,u64,Frozen>;type B=BudgetedBuffer<'static,u64,Building>;type X=BufferLayout<u64>;type X8=BufferLayout<u8>;
type GF=core::result::Result<G<K>,(Error,P<'static,K>)>;type FR=core::result::Result<F,(Error,B)>;
const fn s<X>()->Option<u64>{let n=core::mem::size_of::<X>();if usize::BITS>64&&n>u64::MAX as usize{None}else{Some(n as u64)}}
const fn sum(terms:&[(u64,Option<u64>)])->Option<u64>{let mut i=0;let mut total=0_u64;while i<terms.len(){let v=match terms[i].1{Some(v)=>v,None=>return None};let p=match v.checked_mul(terms[i].0){Some(v)=>v,None=>return None};total=match total.checked_add(p){Some(v)=>v,None=>return None};i+=1;}Some(total)}
pub(super) const fn plan()->Option<u64>{sum(&[(1,s::<&[u64]>()),(1,s::<&Src<'static,K>>()),(9,s::<u64>()),(3,s::<Error>()),(2,s::<R<HostPlan>>()),(2,s::<HostPlan>()),(1,s::<Option<u64>>()),(1,s::<R<u64>>())])}
pub(super) const fn host()->Option<u64>{sum(&[(1,s::<&[u64]>()),(1,s::<&State>()),(5,s::<u64>()),(2,s::<bool>()),(1,s::<R<Src<'static,K>>>()),(1,s::<Src<'static,K>>()),(1,s::<&Src<'static,K>>()),(1,s::<R<HostPlan>>()),(1,s::<HostPlan>()),(1,s::<R<Ledger>>()),(1,s::<Ledger>()),(1,s::<&Ledger>()),(1,s::<R<G<K>>>()),(1,s::<&R<G<K>>>()),(2,s::<Snap>()),(1,s::<R<()>>()),(1,s::<Outcome>()),(1,s::<R<Outcome>>()),(2,s::<Error>())])}
pub(super) const fn before_marks()->Option<u64>{sum(&[(1,s::<&Src<'static,K>>()),(1,s::<&Ledger>()),(1,s::<&State>()),(1,s::<T<'_>>()),(1,s::<u64>()),(1,s::<R<OwnedPlan>>()),(1,s::<OwnedPlan>()),(1,s::<L0>()),(1,s::<L>()),(1,s::<X8>()),(1,s::<N<F>>()),(2,s::<F>()),(1,s::<N<C<'static,'static,'static,K>>>()),(1,s::<C<'static,'static,'static,K>>()),(3,s::<Error>()),(2,s::<Note>()),(1,s::<R<G<K>>>())])}
pub(super) const fn publication()->Option<u64>{sum(&[(1,s::<Src<'static,K>>()),(1,s::<&Src<'static,K>>()),(1,s::<&Ledger>()),(1,s::<&State>()),(1,s::<T<'_>>()),(1,s::<R<P<'static,K>>>()),(2,s::<P<'static,K>>()),(1,s::<GF>()),(1,s::<(Error,P<'static,K>)>()),(3,s::<Error>()),(1,s::<G<K>>()),(1,s::<R<G<K>>>())])}
pub(super) const fn freeze_host()->Option<u64>{sum(&[(1,s::<&[u64]>()),(1,s::<&State>()),(5,s::<u64>()),(1,s::<R<Src<'static,K>>>()),(1,s::<Src<'static,K>>()),(1,s::<&Src<'static,K>>()),(1,s::<R<HostPlan>>()),(1,s::<HostPlan>()),(1,s::<R<Ledger>>()),(1,s::<Ledger>()),(1,s::<&Ledger>()),(2,s::<R<()>>()),(2,s::<Snap>()),(1,s::<FreezeOutcome>()),(1,s::<R<FreezeOutcome>>()),(2,s::<Error>())])}
pub(super) const fn freeze_worker()->Option<u64>{sum(&[(1,s::<&Ledger>()),(1,s::<R<L>>()),(1,s::<L>()),(1,s::<X>()),(1,s::<R<B>>()),(2,s::<B>()),(1,s::<LoanBuffer<'static,u64>>()),(1,s::<&mut LoanBuffer<'static,u64>>()),(2,s::<R<()>>()),(2,s::<*const u64>()),(1,s::<FR>()),(1,s::<(Error,B)>()),(3,s::<Error>()),(2,s::<&[u64]>()),(2,s::<&B>()),(2,s::<usize>()),(1,s::<Option<&u64>>()),(1,s::<&u64>()),(2,s::<u64>()),(9,s::<bool>()),(1,s::<F>())])}
pub(super) const fn drops()->Option<u64>{sum(&[(1,s::<Src<'static,K>>()),(1,s::<C<'static,'static,'static,K>>()),(1,s::<P<'static,K>>()),(1,s::<B>()),(1,s::<F>()),(5,s::<()>())])}
pub(super) const fn parent()->Option<u64>{sum(&[(1,plan()),(1,host()),(1,before_marks()),(1,publication()),(1,freeze_host()),(1,freeze_worker()),(1,drops())])}
#[path="stage_cost_reference.rs"]mod contract;
