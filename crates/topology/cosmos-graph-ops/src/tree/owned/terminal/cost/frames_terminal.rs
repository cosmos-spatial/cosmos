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
pub(super) const fn number_fact<K>()->Option<u64>{sum(&[(1,s::<Option<u64>>()),(1,s::<u64>()),(1,s::<NF>())])}
pub(super) const fn source_tree_input<K>()->Option<u64>{sum(&[(1,s::<SF>()),(4,s::<NF>()),(1,s::<Input>())])}
pub(super) const fn finish_prepared<K>()->Option<u64>{sum(&[(1,s::<P<'_,K>>()),(1,s::<T<'_>>()),(1,s::<Result<G<K>,(Error,P<'_,K>)>>()),(1,s::<G<K>>()),(1,s::<(Error,P<'_,K>)>()),(1,s::<Error>()),(1,s::<P<'_,K>>()),(1,s::<ErrorCode>()),(1,s::<Site>()),(1,s::<Position>()),(1,s::<Trigger>()),(1,s::<NF>()),(1,s::<MF>()),(1,s::<FN>()),(1,s::<N<G<K>>>())])}
pub(super) const fn finish_before<K>()->Option<u64>{sum(&[(1,s::<FN>()),(1,s::<PG>()),(1,s::<Error>()),(1,s::<TF>()),(1,s::<&TF>()),(1,s::<RO>()),(1,s::<Error>())])}
pub(super) const fn finish_after<K>()->Option<u64>{sum(&[(1,s::<FN>()),(1,s::<SF>()),(1,s::<u64>()),(1,s::<&LD>()),(4,s::<Error>()),(2,s::<R<()>>()),(1,s::<J>()),(1,s::<Cleanup>()),(1,s::<MF>()),(1,s::<EF>()),(1,s::<TF>()),(1,s::<&TF>()),(1,s::<RO>()),(1,s::<Error>())])}
pub(super) const fn before_facts<K>()->Option<u64>{sum(&[(1,s::<FN>()),(1,s::<PG>()),(1,s::<EF>()),(1,s::<Site>()),(1,s::<Position>()),(1,s::<Trigger>()),(1,s::<NF>()),(1,s::<SF>()),(1,s::<RF>()),(1,s::<Input>()),(5,s::<NF>()),(1,s::<Resource>()),(1,s::<Operation>()),(1,s::<Module>()),(1,s::<Publication>()),(1,s::<Cleanup>()),(1,s::<TF>())])}
pub(super) const fn after_facts<K>()->Option<u64>{sum(&[(1,s::<FN>()),(1,s::<SF>()),(1,s::<J>()),(1,s::<u64>()),(1,s::<Cleanup>()),(1,s::<EF>()),(1,s::<Site>()),(1,s::<Position>()),(1,s::<Trigger>()),(1,s::<NF>()),(1,s::<Input>()),(1,s::<LedgerState>()),(1,s::<LedgerStateFact>()),(1,s::<Publication>()),(1,s::<SnapshotMoment>()),(1,s::<NF>()),(1,s::<Resource>()),(1,s::<Operation>()),(1,s::<Module>()),(1,s::<TF>())])}
pub(super) const fn creation_cost<K>()->Option<u64>{sum(&[(4,s::<u64>()),(2,s::<R<u64>>()),(1,s::<Option<u64>>()),(2,s::<Error>()),(1,s::<ErrorCode>())])}
