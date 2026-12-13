//! 逐原目标应用严格或非严格下限。只有混用时才恢复原目标在切点和开段上的三态。

use super::{RouteDomain, RouteFeasible, RouteMarginProfile, margin, margin_check, margin_events};
use super::{query, rules_check};
use crate::error::{cancel_at, capacity_error, observe_at, rejected};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::segment_profile::{ClearanceCondition, ClearanceObstacle, ClearanceRule};
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_region_boundary::segment_profile::qualified_route_runs;
use cosmos_runtime::{PreparedResult, ResourceLedger, resource_entry_control_cost};

type Solution<'a> = RouteFeasible<'a, &'a [ClearanceObstacle], &'a [ClearanceRule]>;

impl<'a> Solution<'a> {
    /// 与原目标逐项对应的下限规则。重复目标仍分别保留规则。
    pub fn rules(&self) -> &'a [ClearanceRule] { self.condition }
}

impl RouteMarginProfile<'_> {
    /// 每个目标按原号选择 AtLeast 或 StrictlyGreater。只保留同时满足所有规则的经过。
    pub fn feasible_by_target<'a>(
        &'a self, rules: &'a [ClearanceRule],
    ) -> Result<RouteFeasible<'a, &'a [ClearanceObstacle], &'a [ClearanceRule]>> {
        self.feasible_by_target_with_cancel(rules, CancellationToken::empty())
    }

    /// @brief 求原路径上所有同时满足逐目标净距下限的极大分量。
    /// @pre 每个原目标恰有一项规则。同步调用借用原图、原输入与规则，原几何比较保持不变。
    /// @post 无解正常返回空集。长度不符、资源不足、取消或核对失败不返回部分结果。
    /// @complexity L 个来源、K 个切点，统一规则 O(L+K)。混合规则对 B 个闭盒交对、J 个内部出现
    /// 用 O((L+B) log(L+1)+J log(J+1)+K) 时间与 O(L+J+K) 受控暂存。
    pub fn feasible_by_target_with_cancel<'a>(
        &'a self, rules: &'a [ClearanceRule], cancel: CancellationToken<'_>,
    ) -> Result<RouteFeasible<'a, &'a [ClearanceObstacle], &'a [ClearanceRule]>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        if rules.len() != self.targets().len() {
            return Err(Error { stage: Some(ErrorStage::InputValidation), ..Error::new(ErrorCode::ContractMismatch) });
        }
        let common = uniform(rules, cancel)?;
        let ledger = account(self, rules, common, cancel)?;
        run(self, rules, common, &ledger, cancel, || {})
    }
}

fn uniform(rules: &[ClearanceRule], cancel: CancellationToken<'_>) -> Result<Option<ClearanceCondition>> {
    let first = *rules.first().ok_or_else(rejected)?;
    for &rule in rules {
        observe_at(cancel, ErrorStage::InputValidation)?;
        if rule != first { return Ok(None); }
    }
    Ok(Some(match first {
        ClearanceRule::AtLeast => ClearanceCondition::AtLeast,
        ClearanceRule::StrictlyGreater => ClearanceCondition::StrictlyGreater,
    }))
}

pub(super) fn account(
    map: &RouteMarginProfile<'_>, rules: &[ClearanceRule], common: Option<ClearanceCondition>,
    cancel: CancellationToken<'_>,
) -> Result<ResourceLedger> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let bytes = query::borrowed(map, cancel)?.checked_add(size_of_val(rules) as u64).ok_or_else(capacity_error)?;
    let local = size_of::<(
        [Result<Solution<'_>>; 10], [&[ClearanceRule]; 16], [ClearanceRule; 30],
        [Option<ClearanceCondition>; 12], [Error; 20], [CancellationToken<'_>; 16],
        [usize; 120], [u64; 72], [&[u64]; 16],
    )>() as u64;
    let fixed = query::controls()?.checked_add(local).ok_or_else(capacity_error)?;
    let controls = if common.is_some() { fixed } else {
        margin::controls(fixed)?.checked_add(resource_entry_control_cost::<u8>()?).ok_or_else(capacity_error)?
    };
    ResourceLedger::new(bytes, controls, WORKING_SET_LIMIT, WORKING_SET_LIMIT)
}

pub(super) fn run<'a>(
    profile: &'a RouteMarginProfile<'a>, rules: &'a [ClearanceRule], common: Option<ClearanceCondition>,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<Solution<'a>> {
    let prepared = match common {
        Some(condition) => query::prepare(profile, condition, ledger, cancel),
        None => mixed(profile, rules, ledger, cancel),
    };
    let result = prepared.and_then(|ready| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let runs = ready.finish_for_return().map_err(|(error, _)| error)?;
        Ok(RouteFeasible {
            profile, condition: rules, borrowed_rule_bytes: size_of_val(rules), runs,
        })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn mixed<'l>(
    profile: &RouteMarginProfile<'_>, rules: &[ClearanceRule], ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u64>> {
    let rows = {
        let mut table = margin_events::collect_with_rules(
            profile.pieces, profile.targets(), Some(rules), ledger, cancel,
        )?;
        let order = table.order(ledger, cancel)?;
        let n = u32::try_from(rules.len()).map_err(|_| capacity_error())?;
        margin_check::reduce(&mut table, order.as_slice(), n, ledger, cancel)?
    };
    let periodic = profile.domain == RouteDomain::Loop;
    let cells = profile.len().checked_mul(2).and_then(|k| k.checked_sub(usize::from(!periodic)))
        .ok_or_else(capacity_error)?;
    let frozen = qualified_route_runs(rows.len(), cells, periodic, |j| {
        let row = rows.get(j)?;
        Ok((row.at, row.after))
    }, ledger, cancel).map_err(cancel_at(ErrorStage::CandidateConstruction))?;
    rules_check::frozen(profile, &rows, frozen.as_slice(), cancel)?;
    drop(rows);
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    frozen.try_prepare_shared().map_err(|(e, _)| e)
}
