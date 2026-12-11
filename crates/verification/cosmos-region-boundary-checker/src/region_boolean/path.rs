use super::{Difference, Execution, InputDomain, Intersection, LineArc, MaterialBooleanOperation, PreparedRegion, PublishedRegion, Union, control_bytes,
    local_intersection};
use crate::publication::{cross_profile, orthogonal_strips, pad_difference, separate, window};
use crate::error::capacity_error;
use cosmos_foundation::{CancellationState, Result};
use core::mem::size_of;

/// 专用方案只适用于线弧域。各运算按自己的前件准入。
pub(super) const fn admits_specialized(operation: MaterialBooleanOperation, domain: InputDomain) -> bool {
    matches!((operation, domain), (Intersection | Union | Difference, LineArc))
}

pub(super) fn fixed_control(operation: MaterialBooleanOperation, domain: InputDomain) -> Result<u64> {
    let common = control_bytes(domain)?;
    if !admits_specialized(operation, domain) { return Ok(common); }
    if operation == Union {
        return common.max(separate::control_bytes()?).checked_add(size_of::<CancellationState>() as u64)
            .ok_or_else(capacity_error);
    }
    if operation == Difference {
        let local = common.checked_add(local_intersection::difference_control_bytes())
            .and_then(|n| n.checked_add(pad_difference::local_control_bytes())).ok_or_else(capacity_error)?;
        return Ok(local.max(pad_difference::control_bytes()?));
    }
    // 各专用路由的计划与构造控制互斥，未命中先退还暂存。
    Ok(common.max(window::control_bytes()?).max(cross_profile::control_bytes()?).max(orthogonal_strips::control_bytes()?))
}

/// 持有本次请求的两个实际角色。尝试只读同一对输入，核对与签发都沿选择的方案完成。
pub(super) struct Request<'a> {
    pub inputs: [&'a PublishedRegion; 2],
    pub operation: MaterialBooleanOperation,
}

impl Request<'_> {
    pub(super) fn fixed_control(&self, domain: InputDomain) -> Result<u64> {
        let base = fixed_control(self.operation, domain)?;
        if matches!((self.operation, domain), (Intersection, LineArc)) && local_intersection::admits(self.inputs) {
            let local = control_bytes(domain)?.checked_add(local_intersection::control_bytes()).ok_or_else(capacity_error)?;
            Ok(base.max(local))
        } else {
            Ok(base)
        }
    }

    pub(super) fn prepare<'l>(
        &self, execute: &Execution<'l, '_>, allow_specialized: bool,
    ) -> Result<PreparedRegion<'l>> {
        self.prepare_with(execute, allow_specialized, |_, _| {})
    }

    pub(super) fn prepare_with<'l>(
        &self, execute: &Execution<'l, '_>, allow_specialized: bool,
        mut before_freeze: impl FnMut(Strategy, &mut [u32]),
    ) -> Result<PreparedRegion<'l>> {
        if allow_specialized && admits_specialized(self.operation, execute.domain) {
            let strategies = match self.operation {
                Union => &[Strategy::Separate][..],
                Difference => &[Strategy::PadDifference],
                _ => &SPECIALIZED,
            };
            for &strategy in strategies {
                if let Some(checked) = strategy.try_prepare(self.inputs, execute, |words| before_freeze(strategy, words))? {
                    return Ok(checked);
                }
            }
        }
        execute.adapt(self.inputs, &|a, b| execute.prepare_boolean(a, b, self.operation))
    }
}

#[derive(Clone, Copy)]
pub(super) enum Strategy { LocalIntersection, Window, CrossProfile, OrthogonalStrips, Separate, PadDifference }
const SPECIALIZED: [Strategy; 4] = [Strategy::LocalIntersection, Strategy::Window, Strategy::CrossProfile, Strategy::OrthogonalStrips];

impl Strategy {
    /// `None` 是该方案自身给出的资格结论。已命中后的预算、构造、冻结、核对或取消错误
    /// 由 `Result` 原样终止整次请求；失败路径没有进入下一策略的返回形式。
    fn try_prepare<'l>(
        self, inputs: [&PublishedRegion; 2], execute: &Execution<'l, '_>,
        before_freeze: impl FnOnce(&mut [u32]),
    ) -> Result<Option<PreparedRegion<'l>>> {
        let Execution { ledger, cancel, .. } = *execute;
        match self {
            Self::LocalIntersection => local_intersection::prepare(inputs, execute, before_freeze),
            Self::Window => window::prepare(inputs, ledger, cancel, before_freeze),
            Self::CrossProfile => cross_profile::prepare(inputs, ledger, cancel, before_freeze),
            Self::OrthogonalStrips => orthogonal_strips::prepare(inputs, ledger, cancel, before_freeze),
            Self::Separate => separate::prepare(inputs, ledger, cancel, before_freeze),
            Self::PadDifference => pad_difference::prepare(inputs, ledger, cancel, |domain| {
                local_intersection::with_difference_sources(domain, cancel, |sources| {
                    execute.adapt_local(inputs, sources, |a, b| execute.prepare_boolean(a, b, Difference))
                })
            }, before_freeze),
        }
    }
}
