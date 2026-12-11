//! P19/P20/P26：真实收口和唯一报告；诊断自身终态不改变业务选择。
use cosmos_foundation::Error;
use cosmos_runtime::ResourceLedger;
use cosmos_diagnostics::{Cleanup, Operation, Publication, TerminalFailureFacts, report_terminal_failure};
use super::{types::{RationalCreationFailure, RationalCreationInputFacts, RationalCreationPlanningFacts},
    facts::{creation_error_facts, creation_input_record, creation_plan_record, creation_observed_record}};

/// 账前无动态存储及可用账目；只投影已取得事实，O(1) 加固定报告/平台IO。
pub(super) fn terminate_before_ledger(failure: RationalCreationFailure,
    input: &RationalCreationInputFacts, planning: &RationalCreationPlanningFacts) -> Error {
    let selected = failure.error;
    let resource = creation_plan_record(planning);
    let cleanup = Cleanup::NoStorageAcquired;
    let () = report_creation_failure(failure, input, resource, cleanup);
    selected
}

/// 前件为 source 已结束、拥有资源已真释；仅防御夹具可故意保留 Pending。
/// 一次真实 seal 后取唯一真实 snapshot；seal 错优先且保留原错，正常取消
/// 交共享机制静默。O(1)加报告/IO；不重试或修写账目，不取得新的动态存储。
pub(super) fn terminate_after_cleanup(failure: RationalCreationFailure,
    input: &RationalCreationInputFacts, planning: &RationalCreationPlanningFacts,
    ledger: &ResourceLedger) -> Error {
    let original = failure.error;
    let sealed = ResourceLedger::seal(ledger);
    let decision = match sealed {
        Ok(()) => { let ok_cleanup = Cleanup::Completed; let ok_decision = (original, ok_cleanup); ok_decision }
        Err(seal_error) => {
            let seal_facts = creation_error_facts(seal_error);
            let failed_cleanup = Cleanup::ErrorReturned(seal_facts);
            let failed_decision = (seal_error, failed_cleanup); failed_decision
        }
    };
    let (selected, cleanup) = decision;
    let snapshot = ResourceLedger::snapshot(ledger);
    let planned = planning.dynamic_peak;
    let site_ref = &failure.site;
    let resource = creation_observed_record(snapshot, planned, site_ref);
    let () = report_creation_failure(failure, input, resource, cleanup);
    selected
}

/// 消费单一 F 并形成完整自持事实，唯一一次调用真实 safe reporter。
/// 不重查输入、推测深层请求或改写原 Error；O(1)加<=2048字节形成及平台IO。
/// 测试观察仅cfg(test)，生产无 TLS、回调或替代 reporter；Outcome 不替业务错误。
fn report_creation_failure(failure: RationalCreationFailure, input: &RationalCreationInputFacts,
    resource: cosmos_diagnostics::Resource, cleanup: Cleanup) {
    let RationalCreationFailure { error, module, site, position, trigger } = failure;
    let original = creation_error_facts(error);
    let input = creation_input_record(input);
    let operation = Operation::RationalNormalize;
    let publication = Publication::NotPublished;
    let facts = TerminalFailureFacts { original, operation, module, site, position, trigger,
        input, resource, publication, cleanup };
    let facts_ref = &facts;
    #[cfg(test)] super::observation::before(facts_ref);
    let _outcome = report_terminal_failure(facts_ref);
    #[cfg(test)] super::observation::after(_outcome);
}

#[cfg(test)]
mod contract;
