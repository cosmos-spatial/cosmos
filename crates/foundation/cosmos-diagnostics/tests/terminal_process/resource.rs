//! 只验证共享机制的真实账目宿主；事实本体、Resource右值和全部父槽均计量。

use cosmos_foundation::{Error, ErrorCode, Result, checked::checked_add};
use cosmos_runtime::{ResourceLedger, LedgerSnapshot, LedgerState, resource_entry_control_cost};
use cosmos_diagnostics::{TerminalFailureFacts, ReportOutcome, Resource, LedgerStateFact,
    SnapshotMoment, NumberFact, Cleanup, report_terminal_failure};
use super::cost::host_static_control_cost;

#[derive(Debug)]
pub struct MechanismHostOutput {
    pub original: Error,
    pub report: ReportOutcome,
    pub resources: LedgerSnapshot,
}

/// 按值拥有事实，B=0但本体完整进入H；无动态取得故D可靠为0。
///
/// 报价/建账失败属于验证准备失败，不声称已经报告。账后先取真实Open快照，
/// 在无动态存储可清理的退出边界投影AfterCleanup/NoStorageAcquired；报告一次
/// 后seal并返回最终快照。报告终态不替换原Error。无额外owner或第二账本。
/// 时间为固定控制加平台IO，受控空间由完整H及实际子链覆盖，机器栈另核。
pub fn run_admitted(mut facts: TerminalFailureFacts) -> Result<MechanismHostOutput> {
    let original = facts.original.error;
    let failure;
    let quote = const { host_static_control_cost() };
    let Some(static_control) = quote else {
        failure = Error::new(ErrorCode::RepresentationCapacityExceeded);
        return Err(failure);
    };
    let runtime_result = resource_entry_control_cost::<u8>();
    let runtime_bound = match runtime_result {
        Ok(value) => value,
        Err(error) => return Err(error),
    };
    let checked = checked_add(static_control, runtime_bound);
    let Some(control) = checked else {
        failure = Error::new(ErrorCode::RepresentationCapacityExceeded);
        return Err(failure);
    };
    let limit = control;
    let created = ResourceLedger::new(0, control, limit, limit);
    let ledger = match created {
        Ok(value) => value,
        Err(error) => return Err(error),
    };
    let ledger_ref = &ledger;
    let mut snapshot = ledger_ref.snapshot();
    let state = snapshot.state;
    let state_fact = match state {
        LedgerState::Open => LedgerStateFact::Open,
        LedgerState::Sealed => LedgerStateFact::Sealed,
        LedgerState::ClosedWithResult => LedgerStateFact::ClosedWithResult,
    };
    let moment = SnapshotMoment::AfterCleanup;
    let current_request = NumberFact::NotApplicable;
    let dynamic_peak = 0u64;
    let planned_dynamic_peak = NumberFact::Known(dynamic_peak);
    let cleanup = Cleanup::NoStorageAcquired;
    let resource = Resource::ObservedWithPlan {
        state: state_fact, moment,
        borrowed: snapshot.borrowed, control: snapshot.exit, used: snapshot.used,
        pending: snapshot.pending, reserved: snapshot.reserved,
        high_water: snapshot.high_water, limit: snapshot.limit,
        current_request, planned_dynamic_peak,
    };
    facts.resource = resource;
    facts.cleanup = cleanup;
    let facts_ref = &facts;
    let report = report_terminal_failure(facts_ref);
    let sealed = ledger_ref.seal();
    match sealed {
        Ok(()) => {}
        Err(error) => return Err(error),
    }
    snapshot = ledger_ref.snapshot();
    let output = MechanismHostOutput { original, report, resources: snapshot };
    Ok(output)
}
