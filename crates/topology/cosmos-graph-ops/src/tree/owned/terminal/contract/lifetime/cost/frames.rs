//! 固定三键独立寿命宿主九父，完整句柄/结果/位置/返回均计量。
use cosmos_foundation::{Error,ErrorCode,Result as R};
use cosmos_runtime::{ResourceLedger as LD,LedgerSnapshot as J};
use cosmos_memory::{BufferLayout,SharedControlLayout};
use cosmos_graph_schema::OwnedSourceTreeLayout as L;
use super::super::types::{LifetimeKind,ReadPlan,ReadOutcome,Words};
use super::super::super::super::cost::arithmetic::{s,sum};
type G=cosmos_graph_checker::OwnedSourceTreeResult<LifetimeKind>;type RR<'a>=cosmos_graph_checker::OwnedSourceTreeReader<'a,LifetimeKind>;type P<'a>=cosmos_index::Position<'a,LifetimeKind>;
type BL=BufferLayout<u64>;type CL=SharedControlLayout<u64>;
pub(super) const fn plan()->Option<u64>{sum(&[(3,s::<u64>()),(1,s::<R<L>>()),(2,s::<L>()),(1,s::<Error>()),(1,s::<&L>()),(1,s::<BL>()),(1,s::<&BL>()),(1,s::<R<CL>>()),(2,s::<CL>()),(1,s::<Error>()),(1,s::<&CL>()),(3,s::<R<u64>>()),(6,s::<u64>()),(3,s::<Error>()),(1,s::<ReadPlan>()),(1,s::<R<ReadPlan>>())])}
pub(super) const fn control()->Option<u64>{sum(&[(2,s::<u64>()),(3,s::<R<u64>>()),(6,s::<u64>()),(3,s::<Error>()),(1,s::<bool>()),(2,s::<R<u64>>())])}
pub(super) const fn run()->Option<u64>{sum(&[(1,s::<G>()),(1,s::<ReadPlan>()),(4,s::<u64>()),(1,s::<R<LD>>()),(2,s::<LD>()),(1,s::<&LD>()),(1,s::<R<Words>>()),(2,s::<R<ReadOutcome>>()),(1,s::<Error>()),(1,s::<()>())])}
pub(super) const fn consume()->Option<u64>{sum(&[(2,s::<G>()),(2,s::<&G>()),(1,s::<R<G>>()),(2,s::<R<Words>>()),(1,s::<Error>()),(3,s::<()>())])}
pub(super) const fn read_three()->Option<u64>{sum(&[(1,s::<&G>()),(1,s::<R<RR<'_>>>()),(2,s::<RR<'_>>()),(1,s::<Error>()),(1,s::<&RR<'_>>()),(1,s::<u64>()),(1,s::<bool>()),(1,s::<ErrorCode>()),(1,s::<Error>()),(3,s::<R<u64>>()),(6,s::<u64>()),(3,s::<Error>()),(1,s::<Words>()),(1,s::<R<Words>>())])}
pub(super) const fn read_at()->Option<u64>{sum(&[(1,s::<&RR<'_>>()),(1,s::<u64>()),(1,s::<R<P<'_>>>()),(2,s::<P<'_>>()),(1,s::<Error>()),(2,s::<R<u64>>())])}
pub(super) const fn finish()->Option<u64>{sum(&[(1,s::<R<Words>>()),(1,s::<&LD>()),(1,s::<R<()>>()),(1,s::<Error>()),(1,s::<()>()),(1,s::<J>()),(1,s::<ReadOutcome>()),(1,s::<R<ReadOutcome>>())])}
pub(super) const fn add()->Option<u64>{sum(&[(3,s::<u64>()),(1,s::<Option<u64>>()),(1,s::<ErrorCode>()),(1,s::<Error>()),(1,s::<R<u64>>())])}
pub(super) const fn drop()->Option<u64>{sum(&[(1,s::<G>()),(1,s::<()>())])}
pub(super) const fn all()->Option<u64>{sum(&[(1,plan()),(1,control()),(1,run()),(1,consume()),(1,read_three()),(1,read_at()),(1,finish()),(1,add()),(1,drop())])}
