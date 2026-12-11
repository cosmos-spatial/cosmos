//! P05：两输入顺序绑定/采集/规划；失败明确消费已形成描述。
use cosmos_foundation::{CancellationState, CancellationToken};
use cosmos_diagnostics::{Module, Site, Position, Trigger};
use crate::IntegerRef;
use super::{input::bind_i128, facts::capture_integer_input_facts, resources::plan_creation_budget,
    types::{CreationResult, RationalCreationInputFacts, RationalCreationPlanningFacts, RationalCreationBudget, RationalCreationFailure}};

/// 完整账前准备；成功只借两个实际数组，预算和失败不借输入。
/// 每步成功才保存事实；任何失败不继续另一转换，消费已有描述且不宣称释放数组。
/// 固定四字及规划 O(1)时间/空间，无申请或额外取消点，独占事实写入。
pub(super) fn prepare_creation_inputs<'n, 'd>(numerator: i128, denominator: i128,
    numerator_storage: &'n mut [u32;4], denominator_storage: &'d mut [u32;4],
    cancellation: Option<&CancellationState>, cancel: CancellationToken<'_>,
    input_facts: &mut RationalCreationInputFacts, planning_facts: &mut RationalCreationPlanningFacts,
) -> CreationResult<(IntegerRef<'n>, IntegerRef<'d>, RationalCreationBudget)> {
    let numerator_write = &mut *numerator_storage;
    let received = bind_i128(numerator, numerator_write, cancel);
    let numerator = match received {
        Ok(matched) => matched,
        Err(error) => {
            let module = Module::Numeric; let site = Site::InputPreparation;
            let position = Position::NotApplicable; let trigger = Trigger::Unavailable;
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure);
        }
    };
    let numerator_ref = &numerator;
    let bits = &mut input_facts.numerator_bits; let limbs = &mut input_facts.numerator_limbs;
    let received = capture_integer_input_facts(numerator_ref, bits, limbs);
    let () = match received {
        Ok(matched) => matched,
        Err(error) => {
            let () = core::mem::drop(numerator);
            let module = Module::Numeric; let site = Site::InputPreparation;
            let position = Position::NotApplicable; let trigger = Trigger::Unavailable;
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure);
        }
    };
    let denominator_write = &mut *denominator_storage;
    let received = bind_i128(denominator, denominator_write, cancel);
    let denominator = match received {
        Ok(matched) => matched,
        Err(error) => {
            let () = core::mem::drop(numerator);
            let module = Module::Numeric; let site = Site::InputPreparation;
            let position = Position::NotApplicable; let trigger = Trigger::Unavailable;
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure);
        }
    };
    let denominator_ref = &denominator;
    let bits = &mut input_facts.denominator_bits; let limbs = &mut input_facts.denominator_limbs;
    let received = capture_integer_input_facts(denominator_ref, bits, limbs);
    let () = match received {
        Ok(matched) => matched,
        Err(error) => {
            let () = core::mem::drop(numerator); let () = core::mem::drop(denominator);
            let module = Module::Numeric; let site = Site::InputPreparation;
            let position = Position::NotApplicable; let trigger = Trigger::Unavailable;
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure);
        }
    };
    let planning_write = &mut *planning_facts;
    let received = plan_creation_budget(numerator_ref, denominator_ref, cancellation, planning_write);
    let budget = match received {
        Ok(matched) => matched,
        Err(failure) => { let () = core::mem::drop(numerator); let () = core::mem::drop(denominator); return Err(failure); }
    };
    let inputs = (numerator, denominator, budget);
    Ok(inputs)
}

#[cfg(test)]
mod contract;
