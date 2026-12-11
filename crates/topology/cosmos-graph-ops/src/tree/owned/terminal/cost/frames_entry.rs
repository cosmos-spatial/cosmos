//! 依批准对象表逐项计量参数、局部、完整Result/聚合与返回；仅const。
use cosmos_foundation::{Error,ErrorCode,Result as R,CancellationState as State,CancellationToken as T};
use cosmos_diagnostics::{ErrorFacts as EF,NumberFact as NF,MissingFact as MF,TerminalFailureFacts as TF,ReportOutcome as RO,Site,Position,Trigger,Input,Resource,Operation,Module,Publication,Cleanup,LedgerStateFact,SnapshotMoment};
use cosmos_runtime::{ResourceLedger as LD,LedgerSnapshot as J,LedgerState};
use cosmos_index::U64KeySource as Src;
use cosmos_graph_checker::{OwnedSourceTreeResult as G,PreparedOwnedSourceTree as P};
use cosmos_graph_schema::{SourceTreeLayout as L0,OwnedSourceTreeLayout as L};
use cosmos_memory::{BufferLayout,SharedControlLayout as CL};
use super::super::{types::{TreeEntryPlan as EP,TreeResources as TR,TreeShapeFacts as SF,TreeResourceFacts as RF,TreePlanningProgress as PG},super::{plan::OwnedPlan as OP,failure::{TreeFailureNote as FN,TreeResult as N}}};
use super::arithmetic::{s,sum};
type X=BufferLayout<u64>;type X8=BufferLayout<u8>;
pub(super) const fn create<K>()->Option<u64>{sum(&[(1,s::<&[u64]>()),(1,s::<Option<&State>>()),(1,s::<R<G<K>>>())])}
pub(super) const fn create_cancel<K>()->Option<u64>{sum(&[(1,s::<&[u64]>()),(1,s::<&State>()),(1,s::<Option<&State>>()),(1,s::<R<G<K>>>())])}
pub(super) const fn entry<K>()->Option<u64>{sum(&[(1,s::<&[u64]>()),(1,s::<Option<&State>>()),(1,s::<u64>()),(1,s::<&State>()),(1,s::<T<'_>>()),(1,s::<PG>()),(1,s::<Site>()),(1,s::<N<()>>()),(1,s::<FN>()),(1,s::<Error>()),(1,s::<&mut PG>()),(1,s::<N<(Src<'_,K>,u64)>>()),(2,s::<(Src<'_,K>,u64)>()),(1,s::<Src<'_,K>>()),(1,s::<u64>()),(1,s::<FN>()),(1,s::<Error>()),(1,s::<&Src<'_,K>>()),(1,s::<&mut PG>()),(1,s::<N<EP>>()),(2,s::<EP>()),(1,s::<FN>()),(1,s::<Error>()),(1,s::<OP>()),(1,s::<TR>()),(1,s::<u64>()),(1,s::<R<LD>>()),(2,s::<LD>()),(1,s::<Error>()),(1,s::<Site>()),(1,s::<Position>()),(1,s::<Trigger>()),(1,s::<NF>()),(1,s::<MF>()),(1,s::<FN>()),(1,s::<Error>()),(1,s::<&Src<'_,K>>()),(1,s::<&LD>()),(1,s::<N<P<'_,K>>>()),(2,s::<P<'_,K>>()),(1,s::<FN>()),(1,s::<SF>()),(1,s::<Error>()),(1,s::<N<G<K>>>()),(1,s::<G<K>>()),(1,s::<FN>()),(1,s::<SF>()),(1,s::<Error>()),(1,s::<R<G<K>>>())])}
pub(super) const fn drop_source<K>()->Option<u64>{sum(&[(1,s::<Src<'_,K>>()),(1,s::<()>())])}
pub(super) const fn drop_prepared<K>()->Option<u64>{sum(&[(1,s::<P<'_,K>>()),(1,s::<()>())])}
