//! P17/P18：结束源借用及消费完整恢复 owner，不在发布成功后增加业务。
use cosmos_foundation::CancellationToken;
use cosmos_runtime::ResourceLedger;
use cosmos_diagnostics::{Module, Site, Position, Trigger};
use crate::{IntegerRef, PreparedRational, Rational, prepare_rational_result};
use super::types::{CreationResult, RationalCreationFailure};

/// 按值接管两个只读描述；实际 worker 返回后消费描述，Prepared 仅借 ledger。
/// 调用方须覆盖 B/E/D；worker 失败已回收内部 owner，保留真实外层观察边界。
/// K为最大位数，保守 O(K³)/O(K) 位；无额外申请、共享写或独立取消点。
pub(super) fn prepare_creation<'l>(numerator: IntegerRef<'_>, denominator: IntegerRef<'_>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> CreationResult<PreparedRational<'l>> {
    let received;
    { let numerator_ref = &numerator; let denominator_ref = &denominator;
        received = prepare_rational_result(numerator_ref, denominator_ref, ledger, cancel); }
    let () = core::mem::drop(numerator); let () = core::mem::drop(denominator);
    let prepared = match received {
        Ok(matched) => matched,
        Err(error) => {
            let module = Module::Numeric; let site = Site::Construction;
            let position = Position::Unavailable; let trigger = Trigger::Unavailable;
            let failure = RationalCreationFailure { error, module, site, position, trigger };
            return Err(failure);
        }
    };
    Ok(prepared)
}

/// 唯一调用 08N finish；失败恢复完整 owner 并真释 payload/control 后才返回 F。
/// 不换 token 重试；成功结果不借 ledger/token，只无失败地包装返回。
/// O(1) 控制及具名释放链，无新申请或共享可写数值状态。
pub(super) fn publish_creation(prepared: PreparedRational<'_>, cancel: CancellationToken<'_>) -> CreationResult<Rational> {
    let received = PreparedRational::finish_for_return(prepared, cancel);
    let value = match received {
        Ok(matched) => matched,
        Err(pair) => {
            let (error, recovered) = pair;
            let () = core::mem::drop(recovered);
            let module = Module::Numeric; let site = Site::Commit;
            let position = Position::NotApplicable; let trigger = Trigger::Unavailable;
            let failure = RationalCreationFailure { error, module, site, position, trigger };
            return Err(failure);
        }
    };
    Ok(value)
}

#[cfg(test)]
mod contract;
