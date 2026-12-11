//! P11～P14/P16：真实容量/布局与受检 B/E/D/R/L，未知事实不填零。
use cosmos_foundation::{CancellationState, Error, ErrorCode, checked::{checked_add, checked_usize_to_u64}};
use cosmos_diagnostics::{Module, Site, Position, Trigger, NumberFact};
use cosmos_memory::{BufferLayout, SharedControlLayout};
use crate::{IntegerRef, NaturalCapacity, rational_normalization_capacity};
use crate::rational::owning::workspace::normalization_layouts;
use super::{cost::creation_control_cost, types::{CreationResult, RationalCreationBudget, RationalCreationPlanningFacts, RationalCreationFailure}};

/// 只有外部state本体计B；标量/数组及引用均由E覆盖。O(1)，无申请或保留借用。
pub(super) fn creation_borrowed_bytes(cancellation: Option<&CancellationState>) -> CreationResult<u64> {
    match cancellation {
        None => { let borrowed = 0_u64; Ok(borrowed) }
        Some(_state) => {
            let count = core::mem::size_of::<CancellationState>();
    let checked = checked_usize_to_u64(count);
    let borrowed = match checked { Some(matched) => matched, None => {
        let code = ErrorCode::RepresentationCapacityExceeded; let error = Error::new(code); let module = Module::Numeric; let site = Site::ResourcePlanning;
            let position = Position::NotApplicable; let trigger = Trigger::Unavailable;
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure); } };
    Ok(borrowed)
        }
    }
}

/// 当前输入四真实容量，完整tuple拆解后复用唯一布局父；O(1)，无申请/改写。
pub(super) fn creation_dynamic_bound(numerator: &IntegerRef<'_>, denominator: &IntegerRef<'_>) -> CreationResult<u64> {
    let received = rational_normalization_capacity(numerator, denominator);
    let capacities = match received { Ok(matched) => matched, Err(error) => { let module = Module::Numeric; let site = Site::ResourcePlanning;
            let position = Position::NotApplicable; let trigger = Trigger::Unavailable;
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure); } };
    let (nc, dc, gc, sc) = capacities;
    let nr = &nc; let dr = &dc; let gr = &gc; let sr = &sc;
    let received = creation_layout_peak(nr, dr, gr, sr);
    received
}

/// 128/129位域界只用真实容量工厂，不伪造数值；O(1)，无申请或共享写。
pub(super) fn creation_domain_dynamic_bound() -> CreationResult<u64> {
    let input_bits = 128_u64; let scratch_bits = 129_u64;
    let received = NaturalCapacity::for_max_bits(input_bits);
    let input = match received { Ok(matched) => matched, Err(error) => { let module = Module::Numeric; let site = Site::ResourcePlanning;
            let position = Position::NotApplicable; let trigger = Trigger::Unavailable;
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure); } };
    let received = NaturalCapacity::for_max_bits(scratch_bits);
    let scratch = match received { Ok(matched) => matched, Err(error) => { let module = Module::Numeric; let site = Site::ResourcePlanning;
            let position = Position::NotApplicable; let trigger = Trigger::Unavailable;
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure); } };
    let nr = &input; let dr = &input; let gr = &input; let sr = &scratch;
    let received = creation_layout_peak(nr, dr, gr, sr);
    received
}

/// 三峰值和全部受检成功后取max；非主导溢出也拒绝，错误仅报真实操作数。
/// Do/Ds/Dc来自真实完整allocation bytes；O(1)，无申请或容量借用输出。
pub(super) fn creation_layout_peak(numerator: &NaturalCapacity, denominator: &NaturalCapacity,
    gcd: &NaturalCapacity, scratch: &NaturalCapacity) -> CreationResult<u64> {
    let received = normalization_layouts(numerator, denominator, gcd, scratch);
    let layouts = match received { Ok(matched) => matched, Err(error) => { let module = Module::Numeric; let site = Site::ResourcePlanning;
            let position = Position::NotApplicable; let trigger = Trigger::Unavailable;
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure); } };
    let (out, scratch) = layouts;
    let out_ref = &out; let scratch_ref = &scratch;
    let out_bytes = BufferLayout::allocation_bytes(out_ref); let scratch_bytes = BufferLayout::allocation_bytes(scratch_ref);
    let received = SharedControlLayout::<u32>::for_type();
    let control = match received { Ok(matched) => matched, Err(error) => { let module = Module::Memory; let site = Site::ResourcePlanning;
            let position = Position::NotApplicable; let trigger = Trigger::Unavailable;
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure); } };
    let control_ref = &control; let control_bytes = SharedControlLayout::allocation_bytes(control_ref);
    let checked = checked_add(out_bytes, scratch_bytes);
    let normalizing = match checked { Some(matched) => matched, None => {
        let code = ErrorCode::RepresentationCapacityExceeded; let error = Error::new(code); let module = Module::Numeric; let site = Site::ResourcePlanning;
            let position = Position::NotApplicable; let trigger = Trigger::CheckedAddOverflow { left: out_bytes, right: scratch_bytes };
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure); } };
    let checked = checked_add(out_bytes, out_bytes);
    let packing = match checked { Some(matched) => matched, None => {
        let code = ErrorCode::RepresentationCapacityExceeded; let error = Error::new(code); let module = Module::Numeric; let site = Site::ResourcePlanning;
            let position = Position::NotApplicable; let trigger = Trigger::CheckedAddOverflow { left: out_bytes, right: out_bytes };
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure); } };
    let checked = checked_add(out_bytes, control_bytes);
    let publishing = match checked { Some(matched) => matched, None => {
        let code = ErrorCode::RepresentationCapacityExceeded; let error = Error::new(code); let module = Module::Numeric; let site = Site::ResourcePlanning;
            let position = Position::NotApplicable; let trigger = Trigger::CheckedAddOverflow { left: out_bytes, right: control_bytes };
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure); } };
    let mut peak = normalizing; let mut larger = packing > peak;
    if larger { peak = packing; }
    larger = publishing > peak; if larger { peak = publishing; }
    Ok(peak)
}

/// 逐成功字段推进PF；R=B+E+D，L=Bmax+E+D128，受检后核R<=L。
/// 固定域内部政策不保证OS分配成功；O(1)，无申请或新取消点，只写独占事实。
pub(super) fn plan_creation_budget(numerator: &IntegerRef<'_>, denominator: &IntegerRef<'_>,
    cancellation: Option<&CancellationState>, facts: &mut RationalCreationPlanningFacts) -> CreationResult<RationalCreationBudget> {
    let received = creation_borrowed_bytes(cancellation);
    let borrowed = match received { Ok(matched) => matched, Err(failure) => return Err(failure) };
    facts.borrowed = Some(borrowed);
    let received = creation_dynamic_bound(numerator, denominator);
    let dynamic_peak = match received { Ok(matched) => matched, Err(failure) => return Err(failure) };
    facts.dynamic_peak = Some(dynamic_peak);
    let received = creation_domain_dynamic_bound();
    let domain_peak = match received { Ok(matched) => matched, Err(failure) => return Err(failure) };
    let received = creation_control_cost();
    let control = match received { Ok(matched) => matched, Err(failure) => return Err(failure) };
    facts.control = Some(control);
    let checked = checked_add(borrowed, control);
    let base = match checked { Some(matched) => matched, None => {
        let code = ErrorCode::RepresentationCapacityExceeded; let error = Error::new(code); let module = Module::Numeric; let site = Site::ResourcePlanning;
            let position = Position::NotApplicable; let trigger = Trigger::CheckedAddOverflow { left: borrowed, right: control };
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure); } };
    let checked = checked_add(base, dynamic_peak);
    let reserved = match checked { Some(matched) => matched, None => {
        let code = ErrorCode::RepresentationCapacityExceeded; let error = Error::new(code); let module = Module::Numeric; let site = Site::ResourcePlanning;
            let position = Position::NotApplicable; let trigger = Trigger::CheckedAddOverflow { left: base, right: dynamic_peak };
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure); } };
    facts.reserved = Some(reserved);
    let state_bytes = core::mem::size_of::<CancellationState>();
    let checked = checked_usize_to_u64(state_bytes);
    let max_borrowed = match checked { Some(matched) => matched, None => {
        let code = ErrorCode::RepresentationCapacityExceeded; let error = Error::new(code); let module = Module::Numeric; let site = Site::ResourcePlanning;
            let position = Position::NotApplicable; let trigger = Trigger::Unavailable;
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure); } };
    let checked = checked_add(max_borrowed, control);
    let domain_base = match checked { Some(matched) => matched, None => {
        let code = ErrorCode::RepresentationCapacityExceeded; let error = Error::new(code); let module = Module::Numeric; let site = Site::ResourcePlanning;
            let position = Position::NotApplicable; let trigger = Trigger::CheckedAddOverflow { left: max_borrowed, right: control };
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure); } };
    let checked = checked_add(domain_base, domain_peak);
    let limit = match checked { Some(matched) => matched, None => {
        let code = ErrorCode::RepresentationCapacityExceeded; let error = Error::new(code); let module = Module::Numeric; let site = Site::ResourcePlanning;
            let position = Position::NotApplicable; let trigger = Trigger::CheckedAddOverflow { left: domain_base, right: domain_peak };
            let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure); } };
    facts.limit = Some(limit);
    let exceeded = reserved > limit;
    if exceeded {
        let code = ErrorCode::BudgetExceeded; let error = Error::new(code);
        let requested = NumberFact::Known(reserved); let available = NumberFact::Known(limit);
        let module = Module::Numeric; let site = Site::ResourcePlanning;
        let position = Position::NotApplicable; let trigger = Trigger::ByteBudget { requested, available };
        let failure = RationalCreationFailure { error, module, site, position, trigger }; return Err(failure);
    }
    let budget = RationalCreationBudget { borrowed, control, dynamic_peak, reserved, limit };
    Ok(budget)
}