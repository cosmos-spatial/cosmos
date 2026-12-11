//! P03/P04：唯一调用编排；两数组保守覆盖至返回，发布后只移动成功值。
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, Result};
use cosmos_diagnostics::{Module, Site, Position, Trigger};
use cosmos_runtime::ResourceLedger;
use crate::Rational;
use super::{types::{RationalCreationInputFacts, RationalCreationPlanningFacts, RationalCreationFailure},
    input::check_external_denominator, preflight::prepare_creation_inputs,
    transfer::{prepare_creation, publish_creation}, termination::{terminate_before_ledger, terminate_after_cleanup}};

/// 同一实际状态形成 token；无新状态、观察、分配或跨调用保留，O(1)。
fn creation_token(cancellation: Option<&CancellationState>) -> CancellationToken<'_> {
    match cancellation { Some(state) => CancellationState::token(state), None => CancellationToken::empty() }
}

/// 固定域完整消费者；静态门禁先于任何运行期业务，无未知费用回退。
/// 两描述对象在 P17 返回前结束，恢复 owner 在 P18 返回前真释；只有清理后
/// 才 seal/snapshot/报告。K<=128，保守 O(K³)/O(K) 位；固定对象由22父报价覆盖。
pub(super) fn create_rational_from_i128_impl(
    numerator: i128, denominator: i128, cancellation: Option<&CancellationState>,
) -> Result<Rational> {
    let () = const { super::cost::CREATION_STATIC_SUPPORTED };
    let mut input = RationalCreationInputFacts {
        numerator_bits: None, numerator_limbs: None, denominator_bits: None, denominator_limbs: None,
    };
    let mut planning = RationalCreationPlanningFacts {
        borrowed: None, control: None, dynamic_peak: None, reserved: None, limit: None,
    };
    let cancel = creation_token(cancellation);
    let checked = check_external_denominator(denominator, cancel);
    let () = match checked {
        Ok(()) => (),
        Err(error) => {
            let code = error.code;
            let module = Module::Numeric;
            let site = Site::InputPreparation;
            let position = Position::NotApplicable;
            let trigger = match code { ErrorCode::ContractMismatch => Trigger::ZeroDivisor, _ => Trigger::Unavailable };
            let failure = RationalCreationFailure { error, module, site, position, trigger };
            let input_ref = &input; let planning_ref = &planning;
            let selected = terminate_before_ledger(failure, input_ref, planning_ref);
            return Err(selected);
        }
    };
    let numerator_zero = 0_u32; let denominator_zero = 0_u32;
    let mut numerator_storage = [numerator_zero; 4]; let mut denominator_storage = [denominator_zero; 4];
    let numerator_write = &mut numerator_storage; let denominator_write = &mut denominator_storage;
    let input_write = &mut input; let planning_write = &mut planning;
    let received = prepare_creation_inputs(numerator, denominator, numerator_write, denominator_write,
        cancellation, cancel, input_write, planning_write);
    let inputs = match received {
        Ok(matched) => matched,
        Err(failure) => {
            let input_ref = &input; let planning_ref = &planning;
            let selected = terminate_before_ledger(failure, input_ref, planning_ref); return Err(selected);
        }
    };
    let (numerator, denominator, budget) = inputs;
    let borrowed = budget.borrowed; let control = budget.control;
    let reserved = budget.reserved; let limit = budget.limit;
    let received = ResourceLedger::new(borrowed, control, reserved, limit);
    let ledger = match received {
        Ok(matched) => matched,
        Err(error) => {
            let () = core::mem::drop(numerator); let () = core::mem::drop(denominator);
            let module = Module::Runtime; let site = Site::ResourceAdmission;
            let position = Position::NotApplicable; let trigger = Trigger::Unavailable;
            let failure = RationalCreationFailure { error, module, site, position, trigger };
            let input_ref = &input; let planning_ref = &planning;
            let selected = terminate_before_ledger(failure, input_ref, planning_ref); return Err(selected);
        }
    };
    let ledger_ref = &ledger;
    let received = prepare_creation(numerator, denominator, ledger_ref, cancel);
    let prepared = match received {
        Ok(matched) => matched,
        Err(failure) => {
            let input_ref = &input; let planning_ref = &planning;
            let selected = terminate_after_cleanup(failure, input_ref, planning_ref, ledger_ref); return Err(selected);
        }
    };
    let received = publish_creation(prepared, cancel);
    let value = match received {
        Ok(matched) => matched,
        Err(failure) => {
            let input_ref = &input; let planning_ref = &planning;
            let selected = terminate_after_cleanup(failure, input_ref, planning_ref, ledger_ref); return Err(selected);
        }
    };
    Ok(value)
}
