//! P06/P21～P25：只投影同次取得的有限事实，不推断未知或重新扫描输入。
use cosmos_foundation::{Error, ErrorCode, Result, checked::checked_usize_to_u64};
use cosmos_runtime::{LedgerSnapshot, LedgerState};
use cosmos_diagnostics::{NumberFact, Input, Resource, ErrorFacts, MissingFact, Site, LedgerStateFact, SnapshotMoment};
use crate::{IntegerRef, NaturalRef};
use super::types::{RationalCreationInputFacts, RationalCreationPlanningFacts};

/// 先保存真实 bit_len，再受检保存 limb 数；失败保留已取得 bit 信息。
/// 仅借描述和两个独占事实槽，零为 bits=1/limbs=0；O(1)，无申请或共享写。
pub(super) fn capture_integer_input_facts(value: &IntegerRef<'_>, bits: &mut Option<u64>, limbs: &mut Option<u64>) -> Result<()> {
    let magnitude = IntegerRef::magnitude(value);
    let bit_len = NaturalRef::bit_len(magnitude);
    *bits = Some(bit_len);
    let slice = NaturalRef::limbs(magnitude);
    let count = <[u32]>::len(slice);
    let checked = checked_usize_to_u64(count);
    let length = match checked {
        Some(matched) => matched,
        None => { let code = ErrorCode::RepresentationCapacityExceeded; let error = Error::new(code); return Err(error); }
    };
    *limbs = Some(length);
    Ok(())
}

/// None严格为未取得；O(1)，无申请、借用输出或共享状态。
pub(super) fn creation_number_fact(value: Option<u64>) -> NumberFact {
    match value { Some(value) => NumberFact::Known(value), None => NumberFact::Unavailable }
}

/// 四项元数据来自已成功的描述读取，三个无单一输出关系的槽明确不适用。
/// 不记录原始有符号全文；O(1)，无申请或 source 借用输出。
pub(super) fn creation_input_record(input: &RationalCreationInputFacts) -> Input {
    let left_bits = input.numerator_bits; let right_bits = input.denominator_bits;
    let left_limbs = input.numerator_limbs; let right_limbs = input.denominator_limbs;
    let left_bits = creation_number_fact(left_bits); let right_bits = creation_number_fact(right_bits);
    let left_limbs = creation_number_fact(left_limbs); let right_limbs = creation_number_fact(right_limbs);
    let output_bit_limit = NumberFact::NotApplicable; let output_slots = NumberFact::NotApplicable;
    let initialized_slots = NumberFact::NotApplicable;
    let record = Input::NaturalPair { left_bits, right_bits, left_limbs, right_limbs, output_bit_limit, output_slots, initialized_slots };
    record
}

/// 部分计划保留五个字段各自的实际取得状态；D不冒旧payload，O(1)，无申请。
pub(super) fn creation_plan_record(planning: &RationalCreationPlanningFacts) -> Resource {
    let borrowed = planning.borrowed; let control = planning.control; let dynamic_peak = planning.dynamic_peak;
    let reserved = planning.reserved; let limit = planning.limit;
    let borrowed = creation_number_fact(borrowed); let control = creation_number_fact(control);
    let dynamic_peak = creation_number_fact(dynamic_peak); let reserved = creation_number_fact(reserved);
    let limit = creation_number_fact(limit);
    let record = Resource::WorkingSetPlan { borrowed, control, dynamic_peak, reserved, limit };
    record
}

/// 逐字段保留真实快照；AfterCleanup是观察时点，不伪造收口成功。
/// Construction当前请求未知，Commit不适用；O(1)，无申请、修改或签发权限。
pub(super) fn creation_observed_record(snapshot: LedgerSnapshot, planned_dynamic_peak: Option<u64>, site: &Site) -> Resource {
    let state = snapshot.state;
    let state = match state { LedgerState::Open => LedgerStateFact::Open, LedgerState::Sealed => LedgerStateFact::Sealed,
        LedgerState::ClosedWithResult => LedgerStateFact::ClosedWithResult };
    let moment = SnapshotMoment::AfterCleanup;
    let borrowed = snapshot.borrowed; let control = snapshot.exit; let used = snapshot.used; let pending = snapshot.pending;
    let reserved = snapshot.reserved; let high_water = snapshot.high_water; let limit = snapshot.limit;
    let current_request = match site { Site::Commit => NumberFact::NotApplicable, _ => NumberFact::Unavailable };
    let planned_dynamic_peak = creation_number_fact(planned_dynamic_peak);
    let record = Resource::ObservedWithPlan { state, moment, borrowed, control, used, pending, reserved,
        high_water, limit, current_request, planned_dynamic_peak };
    record
}

/// 原 Error完整保持；stage未取得，原始输入集合索引不适用。O(1)，无申请。
pub(super) fn creation_error_facts(error: Error) -> ErrorFacts {
    let stage_if_absent = MissingFact::Unavailable; let index_if_absent = MissingFact::NotApplicable;
    let record = ErrorFacts { error, stage_if_absent, index_if_absent };
    record
}

#[cfg(test)]
mod contract;
