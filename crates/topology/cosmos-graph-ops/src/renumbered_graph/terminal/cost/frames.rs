//! 仅终止层所属父H；共同11父继续引用observed_cost的唯一描述。
use cosmos_foundation::{Error,Result as R,CancellationToken as Tok};
use cosmos_diagnostics::*;
use cosmos_graph_checker::{PreparedDirectedRenumberedGraph as Prep,DirectedRenumberedGraphResult as Obj};
use cosmos_runtime::{ResourceLedger as LD,LedgerSnapshot as Snap,LedgerState};
use super::arithmetic::{s,sum};
use super::super::{planning_types::PlanningProgress as PG,raw::RawGraphInputs as Raw};
use super::super::super::observed::{FailureSlot as FS,ObservedGraphFailure as OF};

pub(super) const fn normalize()->Option<u64>{sum(&[(1,s::<FS>()),(1,s::<OF>()),(1,s::<Module>()),(1,s::<Site>()),(1,s::<Position>()),(1,s::<Trigger>()),(1,s::<Input>()),(1,s::<NumberFact>()),(1,s::<OF>())])}
pub(super) const fn error_facts()->Option<u64>{sum(&[(1,s::<Error>()),(2,s::<MissingFact>()),(1,s::<ErrorFacts>())])}
pub(super) const fn finish()->Option<u64>{sum(&[
 (1,s::<Prep>()),(1,s::<&Raw>()),(1,s::<&LD>()),(1,s::<Tok>()),(1,s::<u64>()),
 (1,s::<core::result::Result<Obj,(Error,Prep)>>()),(1,s::<Obj>()),(1,s::<(Error,Prep)>()),(1,s::<Error>()),(1,s::<Prep>()),
 (1,s::<Module>()),(1,s::<Site>()),(1,s::<Position>()),(1,s::<Trigger>()),(1,s::<Input>()),(1,s::<NumberFact>()),
 (1,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<usize>()),(1,s::<OF>()),(1,s::<FS>()),(1,s::<R<Obj>>())
])}
pub(super) const fn before_facts()->Option<u64>{sum(&[
 (1,s::<Error>()),(1,s::<FS>()),(1,s::<&PG>()),(1,s::<OF>()),(1,s::<Module>()),(1,s::<Site>()),(1,s::<Position>()),(1,s::<Trigger>()),(1,s::<Input>()),(1,s::<NumberFact>()),
 (1,s::<ErrorFacts>()),(5,s::<Option<u64>>()),(5,s::<NumberFact>()),(1,s::<Resource>()),(1,s::<Operation>()),(1,s::<Publication>()),(1,s::<Cleanup>()),(1,s::<TerminalFailureFacts>())
])}
pub(super) const fn after_facts()->Option<u64>{sum(&[
 (1,s::<Error>()),(1,s::<FS>()),(1,s::<Snap>()),(1,s::<u64>()),(1,s::<Cleanup>()),(1,s::<OF>()),
 (1,s::<Module>()),(1,s::<Site>()),(1,s::<Position>()),(1,s::<Trigger>()),(1,s::<Input>()),(1,s::<NumberFact>()),(1,s::<ErrorFacts>()),
 (1,s::<LedgerState>()),(1,s::<LedgerStateFact>()),(1,s::<SnapshotMoment>()),(1,s::<NumberFact>()),(1,s::<Resource>()),(1,s::<Operation>()),(1,s::<Publication>()),(1,s::<TerminalFailureFacts>())
])}
pub(super) const fn before()->Option<u64>{sum(&[(1,s::<Error>()),(1,s::<FS>()),(1,s::<PG>()),(1,s::<&PG>()),(1,s::<TerminalFailureFacts>()),(1,s::<&TerminalFailureFacts>()),(1,s::<ReportOutcome>()),(1,s::<R<Obj>>())])}
pub(super) const fn after()->Option<u64>{sum(&[(1,s::<Error>()),(1,s::<FS>()),(1,s::<&LD>()),(1,s::<u64>()),(2,s::<R<()>>()),(3,s::<Error>()),(1,s::<Snap>()),(1,s::<ErrorFacts>()),(1,s::<Cleanup>()),(1,s::<TerminalFailureFacts>()),(1,s::<&TerminalFailureFacts>()),(1,s::<ReportOutcome>()),(1,s::<R<Obj>>())])}
pub(super) const fn query()->Option<u64>{sum(&[(6,s::<u64>()),(2,s::<R<u64>>()),(2,s::<Error>()),(1,s::<bool>()),(1,s::<Option<u64>>()),(1,s::<cosmos_foundation::ErrorCode>())])}
