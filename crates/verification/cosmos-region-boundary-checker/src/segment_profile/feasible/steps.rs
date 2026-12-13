use super::{FeasibleInterval, entry::invalid, super::entry};
use crate::error::{cancel_at, capacity_error, observe_at, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::{cmp::Ordering::{Equal, Greater, Less}, mem::size_of, ops::RangeInclusive};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_region_boundary::segment_profile::{Exact, Parameter, first_step};
use cosmos_runtime::ResourceLedger;

impl FeasibleInterval {
    /// 把本区间限制到 k/q，返回全部可行编号的闭区间。无格点时返回 None。
    /// q 为正等分数，不代表每步的物理长度。
    pub fn steps(self, q: u32) -> Result<Option<RangeInclusive<u32>>> {
        self.steps_with_cancel(q, CancellationToken::empty())
    }

    /// @brief 在整数域 0≤k≤q 精确求解 k/q 落在本区间的所有 k。
    /// @pre q>0。分量的端点和开闭取自已核验的可行集。
    /// @post 两端都用真实参数比较，不舍入。输入、资源、检查失败和取消与空解分开。
    /// @complexity O(log(q+1)) 次比较，单调用独占一个定容根式工作区。
    pub fn steps_with_cancel(
        self, q: u32, cancel: CancellationToken<'_>,
    ) -> Result<Option<RangeInclusive<u32>>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        if q == 0 { return Err(invalid()); }
        observe_at(cancel, ErrorStage::ResourceAdmission)?;
        let ledger = budget(cancel)?;
        let result = entry::with_workspace(&ledger, cancel, |work| verified(self, q, work, cancel));
        ledger.seal()?;
        let indices = result?;
        observe_at(cancel, ErrorStage::Commit)?;
        Ok(indices)
    }
}

/// 单项和整批共用的真实端点比较及独立邻点核验，借用外层已计量的工作区。
pub(super) fn verified(
    interval: FeasibleInterval, q: u32, work: &mut Exact<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<Option<RangeInclusive<u32>>> {
    observe_at(cancel, ErrorStage::CandidateConstruction)?;
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let a = first_step(interval.lower().0, interval.includes_lower(), q, work, cancel).map_err(construct)?;
    let b = first_step(interval.upper().0, !interval.includes_upper(), q, work, cancel).map_err(construct)?;
    observe_at(cancel, ErrorStage::CandidateValidation)?;
    check(interval, q, a, b, work).map_err(cancel_at(ErrorStage::CandidateValidation))
}

fn budget(cancel: CancellationToken<'_>) -> Result<ResourceLedger> {
    let local = size_of::<(
        [FeasibleInterval; 8], [Parameter; 24], [u64; 64], [Result<Option<RangeInclusive<u32>>>; 6],
    )>() as u64;
    let borrowed = u64::try_from(cancel.borrowed_state_bytes()).map_err(|_| capacity_error())?;
    ResourceLedger::new(borrowed, entry::controls(local)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)
}

// 不重跑二分。由区间凸性，核实首尾成员和紧邻排除即可覆盖全部格点。
// 空集则需要显式分割，两侧分别由不同的端点排除。
fn check(
    interval: FeasibleInterval, q: u32, a: u64, b: u64, work: &mut Exact<'_, '_>,
) -> Result<Option<RangeInclusive<u32>>> {
    let end = u64::from(q) + 1;
    require(a <= b && b <= end)?;
    let mut outside = |k: u64| -> Result<(bool, bool)> {
        let point = Parameter::ratio(k.into(), q.into());
        let left = work.compare(point, interval.lower().0)?;
        let right = work.compare(point, interval.upper().0)?;
        Ok((
            left == Less || (left == Equal && !interval.includes_lower()),
            right == Greater || (right == Equal && !interval.includes_upper()),
        ))
    };
    if a > 0 { require(outside(a - 1)?.0)?; }
    if b < end { require(outside(b)?.1)?; }
    if a == b { return Ok(None); }
    require(outside(a)? == (false, false) && outside(b - 1)? == (false, false))?;
    Ok(Some((a as u32)..=((b - 1) as u32)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_foundation::CancellationState;

    #[test]
    fn step_budget_includes_the_external_state() {
        let state = CancellationState::new();
        for cancel in [CancellationToken::empty(), state.token()] {
            let ledger = budget(cancel).unwrap();
            assert_eq!(ledger.snapshot().borrowed, cancel.borrowed_state_bytes() as u64);
            ledger.seal().unwrap();
        }
    }
}
