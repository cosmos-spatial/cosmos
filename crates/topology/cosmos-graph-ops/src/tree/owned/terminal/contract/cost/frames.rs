//! 具名阶段宿主完整父，按批准绑定逐项计入，全部仅const。
use core::cell::Cell;
use cosmos_diagnostics::Site;
use cosmos_foundation::{CancellationState as State,CancellationToken as T,Error,Result as R};
use cosmos_index::U64KeySource as Src;
use cosmos_runtime::{ResourceLedger as LD,LedgerSnapshot as J,PendingCharge};
use cosmos_graph_checker::{PreparedOwnedSourceTree as P,OwnedSourceTreeResult as G};
use super::super::{kinds::StageKind,types::{StagePlan,StageObservation,BeforeObservation}};
use super::super::super::{types::{TreeEntryPlan as EP,TreeResources as TR,TreeShapeFacts as SF,TreePlanningProgress as PG},super::{plan::OwnedPlan as OP,failure::{TreeFailureNote as FN,TreeResult as N}},observation::{Trace,Expected}};
use super::super::super::cost::arithmetic::{s,sum};
pub(super) const fn plan<K>()->Option<u64>{sum(&[(1,s::<&[u64]>()),(1,s::<&State>()),(1,s::<u64>()),(1,s::<PG>()),(1,s::<Option<&State>>()),(1,s::<&mut PG>()),(1,s::<N<(Src<'_,K>,u64)>>()),(2,s::<(Src<'_,K>,u64)>()),(1,s::<FN>()),(1,s::<Error>()),(1,s::<Src<'_,K>>()),(1,s::<u64>()),(1,s::<&Src<'_,K>>()),(1,s::<N<EP>>()),(2,s::<EP>()),(1,s::<FN>()),(1,s::<Error>()),(1,s::<OP>()),(1,s::<TR>()),(3,s::<u64>()),(5,s::<R<u64>>()),(10,s::<u64>()),(5,s::<Error>()),(1,s::<SF>()),(1,s::<StagePlan<'_,K>>()),(1,s::<R<StagePlan<'_,K>>>())])}
pub(super) const fn worker<K>()->Option<u64>{sum(&[(1,s::<Src<'_,K>>()),(1,s::<OP>()),(1,s::<&LD>()),(1,s::<&State>()),(1,s::<StageKind>()),(1,s::<&Src<'_,K>>()),(1,s::<T<'_>>()),(1,s::<N<P<'_,K>>>()),(1,s::<P<'_,K>>()),(2,s::<FN>()),(1,s::<bool>()),(1,s::<N<G<K>>>()),(1,s::<G<K>>()),(3,s::<Error>()),(2,s::<cosmos_foundation::ErrorCode>()),(5,s::<()>()),(1,s::<R<FN>>())])}
pub(super) const fn host<K>()->Option<u64>{sum(&[(1,s::<&[u64]>()),(1,s::<&State>()),(1,s::<StageKind>()),(2,s::<u64>()),(1,s::<R<StagePlan<'_,K>>>()),(2,s::<StagePlan<'_,K>>()),(1,s::<Error>()),(1,s::<Src<'_,K>>()),(1,s::<OP>()),(1,s::<TR>()),(1,s::<SF>()),(5,s::<u64>()),(1,s::<R<LD>>()),(2,s::<LD>()),(1,s::<Error>()),(1,s::<&LD>()),(1,s::<R<FN>>()),(1,s::<FN>()),(1,s::<bool>()),(1,s::<u64>()),(2,s::<Option<PendingCharge<'_>>>()),(1,s::<R<PendingCharge<'_>>>()),(2,s::<PendingCharge<'_>>()),(5,s::<Error>()),(1,s::<Cell<Trace>>()),(1,s::<&Cell<Trace>>()),(1,s::<Expected>()),(1,s::<Trace>()),(3,s::<J>()),(1,s::<R<()>>()),(1,s::<()>()),(1,s::<StageObservation>()),(1,s::<R<StageObservation>>())])}
pub(super) const fn before<K>()->Option<u64>{sum(&[(1,s::<&[u64]>()),(1,s::<&State>()),(1,s::<u64>()),(1,s::<PG>()),(1,s::<Option<&State>>()),(1,s::<&mut PG>()),(1,s::<N<(Src<'_,K>,u64)>>()),(2,s::<(Src<'_,K>,u64)>()),(1,s::<FN>()),(1,s::<Error>()),(1,s::<Src<'_,K>>()),(1,s::<u64>()),(1,s::<T<'_>>()),(1,s::<Site>()),(1,s::<N<()>>()),(1,s::<FN>()),(1,s::<cosmos_foundation::ErrorCode>()),(2,s::<Error>()),(1,s::<Cell<Trace>>()),(1,s::<&Cell<Trace>>()),(1,s::<Expected>()),(1,s::<Trace>()),(1,s::<BeforeObservation>()),(1,s::<R<BeforeObservation>>()),(3,s::<()>())])}
pub(super) const fn query<K>()->Option<u64>{sum(&[(2,s::<R<u64>>()),(4,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<Error>()),(1,s::<cosmos_foundation::ErrorCode>())])}
pub(super) const fn seal<K>()->Option<u64>{sum(&[(1,s::<&LD>()),(3,s::<Error>()),(1,s::<R<()>>())])}
pub(super) const fn add<K>()->Option<u64>{sum(&[(3,s::<u64>()),(1,s::<Option<u64>>()),(1,s::<cosmos_foundation::ErrorCode>()),(1,s::<Error>()),(1,s::<R<u64>>())])}
pub(super) const fn sub<K>()->Option<u64>{sum(&[(3,s::<u64>()),(1,s::<Option<u64>>()),(1,s::<cosmos_foundation::ErrorCode>()),(1,s::<Error>()),(1,s::<R<u64>>())])}
pub(super) const fn drop_source<K>()->Option<u64>{sum(&[(1,s::<Src<'_,K>>()),(1,s::<()>())])}
pub(super) const fn drop_prepared<K>()->Option<u64>{sum(&[(1,s::<P<'_,K>>()),(1,s::<()>())])}
pub(super) const fn drop_result<K>()->Option<u64>{sum(&[(1,s::<G<K>>()),(1,s::<()>())])}
pub(super) const fn all<K>()->Option<u64>{sum(&[(1,plan::<K>()),(1,worker::<K>()),(1,host::<K>()),(1,before::<K>()),(1,query::<K>()),(1,seal::<K>()),(1,add::<K>()),(1,sub::<K>()),(1,drop_source::<K>()),(1,drop_prepared::<K>()),(1,drop_result::<K>()),(1,super::super::super::observation::cost::finish())])}
