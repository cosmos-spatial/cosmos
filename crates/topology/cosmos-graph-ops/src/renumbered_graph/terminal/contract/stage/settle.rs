//! worker 无论成功失败都经过的真实收尾；不伪造 ClosedWithResult 历史。
use cosmos_foundation::Result;
use cosmos_runtime::{LedgerState, ResourceLedger};
use super::types::Settlement;

/// Open 才真实 seal，Sealed/ClosedWithResult 跳过；始终返回真实最终快照。
/// 跳过时 Ok(()) 仅表示本父无新增错误，不能单独证明已封账。
/// 前件为 worker 已消费全部恢复 owner；O(1)，无分配/报告/共享写，E 持续保留。
pub(super) fn settle_stage(ledger: &ResourceLedger) -> Settlement {
    let before = ledger.snapshot();
    let phase = before.state;
    let mut outcome: Result<()> = Ok(());
    match phase {
        LedgerState::Open => { let actual_seal = ledger.seal(); outcome = actual_seal; }
        LedgerState::Sealed | LedgerState::ClosedWithResult => {}
    }
    let after = ledger.snapshot();
    let assembled = (outcome, after);
    assembled
}
