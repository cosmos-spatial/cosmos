//! 联合交接与Pending重试的调用者完整槽；不由生产C_C/C_R代替。
use cosmos_foundation::{CancellationState as State,CancellationToken as T,Error,Result as R};
use cosmos_index::U64KeySource as Src;
use cosmos_memory::{Building,Frozen};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger as Ledger,LedgerSnapshot as Snap,PendingCharge};
use super::super::super::{CheckedOwnedSourceTree as C,PreparedOwnedSourceTree as P,OwnedSourceTreeResult as G};
type RP=cosmos_runtime::PreparedResult<'static,u64>;
type F=BudgetedBuffer<'static,u64,Frozen>;type B8=BudgetedBuffer<'static,u8,Building>;
type CR<'a,K>=core::result::Result<C<'a,'a,'a,K>,(Error,F)>;
type PR<'a,K>=core::result::Result<P<'static,K>,(Error,C<'a,'a,'a,K>)>;
type GF<K>=core::result::Result<G<K>,(Error,P<'static,K>)>;
type JV=(R<()>,Snap,Snap);type PV<K>=(G<K>,bool,Snap);type PO<K>=(R<PV<K>>,Snap);
const fn s<X>()->Option<u64>{let n=core::mem::size_of::<X>();if usize::BITS>64&&n>u64::MAX as usize{None}else{Some(n as u64)}}
const fn sum(terms:&[(u64,Option<u64>)])->Option<u64>{let mut i=0;let mut total=0_u64;while i<terms.len(){let v=match terms[i].1{Some(v)=>v,None=>return None};let p=match v.checked_mul(terms[i].0){Some(v)=>v,None=>return None};total=match total.checked_add(p){Some(v)=>v,None=>return None};i+=1;}Some(total)}
pub(super) const fn joint_host<K>()->Option<u64>{sum(&[(2,s::<&[u64]>()),(1,s::<&State>()),(1,s::<u64>()),(1,s::<R<Src<'_,K>>>()),(1,s::<Src<'_,K>>()),(1,s::<&Src<'_,K>>()),(1,s::<R<Ledger>>()),(1,s::<Ledger>()),(1,s::<&Ledger>()),(2,s::<R<()>>()),(2,s::<Snap>()),(1,s::<JV>()),(1,s::<R<JV>>()),(2,s::<Error>())])}
pub(super) const fn joint_worker<K>()->Option<u64>{sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&[u64]>()),(1,s::<&Ledger>()),(1,s::<&State>()),(1,s::<T<'_>>()),(1,s::<R<F>>()),(2,s::<F>()),(2,s::<*const u64>()),(1,s::<u64>()),(1,s::<R<B8>>()),(1,s::<B8>()),(2,s::<&F>()),(2,s::<&[u64]>()),(1,s::<&mut B8>()),(2,s::<R<()>>()),(5,s::<Error>()),(1,s::<CR<'_,K>>()),(1,s::<(Error,F)>()),(1,s::<C<'_,'_,'_,K>>()),(4,s::<bool>())])}
pub(super) const fn pending_host<K>()->Option<u64>{sum(&[(2,s::<&[u64]>()),(1,s::<&State>()),(1,s::<u64>()),(1,s::<bool>()),(1,s::<R<Src<'_,K>>>()),(1,s::<Src<'_,K>>()),(1,s::<&Src<'_,K>>()),(1,s::<R<Ledger>>()),(1,s::<Ledger>()),(1,s::<&Ledger>()),(1,s::<R<PV<K>>>()),(1,s::<&R<PV<K>>>()),(1,s::<R<()>>()),(1,s::<Snap>()),(1,s::<PO<K>>()),(1,s::<R<PO<K>>>()),(2,s::<Error>())])}
// 两次match的Ok(value)与外层checked/prepared分别保留完整C/P槽。
pub(super) const fn pending_worker<K>()->Option<u64>{sum(&[(1,s::<&Src<'_,K>>()),(1,s::<&[u64]>()),(1,s::<&Ledger>()),(1,s::<&State>()),(7,s::<bool>()),(1,s::<T<'_>>()),(1,s::<R<F>>()),(2,s::<F>()),(1,s::<u64>()),(1,s::<R<B8>>()),(1,s::<B8>()),(1,s::<CR<'_,K>>()),(3,s::<C<'_,'_,'_,K>>()),(1,s::<(Error,F)>()),(1,s::<PR<'_,K>>()),(5,s::<P<'static,K>>()),(1,s::<(Error,C<'_,'_,'_,K>)>()),(2,s::<*const u64>()),(1,s::<R<PendingCharge<'static>>>()),(1,s::<PendingCharge<'static>>()),(2,s::<Snap>()),(2,s::<GF<K>>()),(2,s::<(Error,P<'static,K>)>()),(2,s::<G<K>>()),(2,s::<PV<K>>()),(1,s::<R<PV<K>>>()),(7,s::<Error>()),(2,s::<&RP>()),(2,s::<&[u64]>())])}
// Pending没有Drop；此处单列显式cancel的按值责任与无失败返回。
pub(super) const fn drops<K>()->Option<u64>{sum(&[(1,s::<F>()),(1,s::<B8>()),(1,s::<C<'_,'_,'_,K>>()),(1,s::<P<'static,K>>()),(1,s::<PendingCharge<'static>>()),(5,s::<()>())])}
pub(super) const fn parent<K>()->Option<u64>{sum(&[(1,joint_host::<K>()),(1,joint_worker::<K>()),(1,pending_host::<K>()),(1,pending_worker::<K>()),(1,drops::<K>())])}
#[path="handoff_cost_reference.rs"]mod contract;
pub(super) fn independent_parent<K>()->u128{contract::independent_parent::<K>()}
