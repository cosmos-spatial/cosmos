use cosmos_foundation::{Error,Result};
use cosmos_runtime::LedgerSnapshot;
use cosmos_index::U64KeySource;
use super::super::{types::{TreeResources,TreeShapeFacts},super::plan::OwnedPlan,observation::Trace};
pub(super) type StagePlan<'i,K>=(U64KeySource<'i,K>,OwnedPlan,TreeResources,TreeShapeFacts);
/// 只在全部owner消费后返回，保留同次真实report记录及收口状态。
pub(super) struct StageObservation{pub(super) returned:Error,pub(super) before:LedgerSnapshot,pub(super) after:LedgerSnapshot,pub(super) final_snapshot:LedgerSnapshot,pub(super) teardown_seal:Result<()>,pub(super) trace:Trace}
pub(super) type BeforeObservation=(Error,Trace);
