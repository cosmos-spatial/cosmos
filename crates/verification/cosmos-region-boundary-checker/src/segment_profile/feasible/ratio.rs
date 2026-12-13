//! 已验直段或圆图分量内的有理样点。最大允许分母沿用各参数类型的构造合同。

use super::{FeasibleInterval, entry::invalid, ratio_check};
use super::super::{ClearanceParameter, map::Coordinate};
use crate::arc_profile::ArcClearanceParameter;
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::{cmp::Ordering::{self, Equal, Greater, Less}, mem::size_of};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_region_boundary::clearance_ratio::{self, Fraction};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// 坐标域与原有 from_ratio、from_chart_ratio 一致。调用方不需要指定图号。
pub trait Ratio: Coordinate {
    type Limit: Copy + Into<u64>;
    fn chart(self) -> u8;
    fn ratio(chart: u8, f: Fraction) -> Result<Self>;
}

impl Ratio for ClearanceParameter {
    type Limit = u32;
    fn chart(self) -> u8 { 0 }
    fn ratio(chart: u8, f: Fraction) -> Result<Self> {
        require(chart == 0)?;
        Self::from_ratio(u32::try_from(f.a).map_err(|_| rejected())?,
            u32::try_from(f.b).map_err(|_| rejected())?)
    }
}

impl Ratio for ArcClearanceParameter {
    type Limit = u64;
    fn chart(self) -> u8 { self.chart_index() }
    fn ratio(chart: u8, f: Fraction) -> Result<Self> {
        Self::from_chart_ratio(chart,f.a,f.b)
    }
}

impl<P: Ratio> FeasibleInterval<P> {
    /// 求分量内分母最小且不超过上限的有理参数。同分母时取原行程最早位置。
    pub fn simplest_ratio(self, max_denominator: P::Limit) -> Result<Option<P>> {
        self.simplest_ratio_with_cancel(max_denominator,CancellationToken::empty())
    }

    /// @brief 在一个非空精确区间内寻找有限分母的实际成员，保留开端、孤点及整周首尾。
    /// @pre 上限 M>0。直段参数为 u32 比值，圆图为 u64 半角正切比值，不表示弧长份数。
    /// @post None 只表示没有满足本上限的分数。返回的参数自持，错误或取消不交付。
    /// @complexity O(log(M+1)) 次精确比较，一份定容受控工作区，无共享可变状态。
    pub fn simplest_ratio_with_cancel(
        self, max_denominator: P::Limit, cancel: CancellationToken<'_>,
    ) -> Result<Option<P>> {
        observe_at(cancel,ErrorStage::InputValidation)?;
        let limit = max_denominator.into();
        if limit == 0 { return Err(invalid()); }
        observe_at(cancel,ErrorStage::ResourceAdmission)?;
        let ledger = budget::<P>(cancel)?;
        publish(self,limit,&ledger,cancel,|| {})
    }
}

fn budget<P: Ratio>(cancel: CancellationToken<'_>) -> Result<ResourceLedger> {
    let bytes = u64::try_from(cancel.borrowed_state_bytes()).map_err(|_| capacity_error())?;
    ResourceLedger::new(bytes,controls::<P>()?,WORKING_SET_LIMIT,WORKING_SET_LIMIT)
}

pub(in crate::segment_profile) fn controls<P: Ratio>() -> Result<u64> {
    let local = size_of::<(
        [FeasibleInterval<P>; 12], [P; 36], [Result<Option<P>>; 8], [Fraction; 32],
        [u128; 32], [u64; 64], [usize; 72], [CancellationToken<'_>; 18], [Error; 18],
    )>() as u64;
    P::controls(local)
}

fn publish<P: Ratio>(
    run: FeasibleInterval<P>, limit: u64, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<Option<P>> {
    let result = solve(run,limit,ledger,cancel);
    ledger.seal()?;
    let sample = result?;
    before_commit();
    observe_at(cancel,ErrorStage::Commit)?;
    Ok(sample)
}

/// 在本次账目内求已验非空区间的最简样点。上限为正且不超过参数类型的构造域。
/// 不在此层封账，原单片或复合路径调用方负责最后提交。
pub(in crate::segment_profile) fn solve<P: Ratio>(
    run: FeasibleInterval<P>, limit: u64, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<P>> {
    let mut words = BudgetedScratch::try_allocate_filled(ledger,P::words()?,0u32,cancel)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    let mut compare = |a: P,b| a.compare_in(b,words.as_mut_slice(),cancel);
    let chart = run.upper().chart();
    let check = ErrorStage::CandidateValidation;
    // 按原行程顺序检查出发和各图末端。短尾图的 1/1 可能在实际域外，须与原上端比较。
    let start = P::ratio(0,Fraction { a:0,b:1 })?;
    for item in core::iter::once(Ok(start)).chain((0..=chart).map(|i| P::ratio(i,Fraction { a:1,b:1 }))) {
        observe_at(cancel,check)?;
        let t = item?;
        if classify(run,t,&mut compare).map_err(cancel_at(check))? == Equal { return Ok(Some(t)); }
    }
    // 连通分量内没有接缝，所有成员都在上端所在图的局部坐标 (0,1) 内。
    let stage = ErrorStage::CandidateConstruction;
    observe_at(cancel,stage)?;
    let bounds = clearance_ratio::neighbors(limit,|f| {
        classify(run,P::ratio(chart,f)?,&mut compare)
    },cancel).map_err(cancel_at(stage))?;
    observe_at(cancel,check)?;
    ratio_check::verify(run,limit,bounds,compare).map_err(cancel_at(check))
}

fn classify<P: Ratio>(
    run: FeasibleInterval<P>, t: P, cmp: &mut impl FnMut(P,P) -> Result<Ordering>,
) -> Result<Ordering> {
    let left = cmp(t,run.lower())?;
    if left == Less || left == Equal && !run.includes_lower() { return Ok(Less); }
    let right = cmp(t,run.upper())?;
    if right == Greater || right == Equal && !run.includes_upper() { return Ok(Greater); }
    Ok(Equal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_foundation::{CancellationState,ErrorCode};
    use cosmos_runtime::LedgerState;

    fn sample_domain() -> FeasibleInterval {
        let edge = |a,b| (ClearanceParameter::from_ratio(a,b).unwrap(),false);
        FeasibleInterval::clipped(edge(1,3),edge(1,2))
    }

    #[test]
    fn determinant_range_and_both_exclusions_are_required_before_declaring_minimality() {
        let token = CancellationToken::empty();
        let run = sample_domain();
        let ledger = budget::<ClearanceParameter>(token).unwrap();
        crate::segment_profile::entry::with_workspace(&ledger,token,|work| {
            let check = |limit,bounds,exact: &mut cosmos_region_boundary::segment_profile::Exact<'_, '_>| {
                ratio_check::verify(run,limit,bounds,|a,b| exact.compare(a.0,b.0))
            };
            let f = |a,b| Fraction { a,b };
            let good = [f(1,3),f(1,2)];
            assert!(check(4,good,work)?.is_none());
            assert_eq!(check(5,good,work)?.unwrap().parts().denominator,5);
            for bounds in [
                [f(1,2),f(1,3)], [f(0,1),f(1,1)], [f(1,4),f(1,2)],
                [f(1,3),f(2,5)], [f(2,5),f(1,2)], [f(0,0),f(1,1)],
                [f(9,3),f(1,2)], [f(1,3),f(1,u64::MAX)],
            ] {
                assert_eq!(check(5,bounds,work).unwrap_err().code,ErrorCode::CandidateRejected);
            }
            Ok(())
        }).unwrap();
        ledger.seal().unwrap();
    }

    #[test]
    fn no_fraction_is_published_after_a_budget_error_or_commit_cancellation() {
        let run = sample_domain();
        let state = CancellationState::new();
        let token = state.token();
        let ledger = budget::<ClearanceParameter>(token).unwrap();
        let snap = ledger.snapshot();
        assert_eq!(snap.borrowed,token.borrowed_state_bytes() as u64);
        let limit = snap.borrowed+snap.exit;
        let restricted = ResourceLedger::new(snap.borrowed,snap.exit,limit,limit).unwrap();
        let err = publish(run,5,&restricted,token,|| panic!("不得提交")).unwrap_err();
        assert_eq!(err.code,ErrorCode::BudgetExceeded);
        let err = publish(run,5,&ledger,token,|| {
            assert_eq!(ledger.snapshot().state,LedgerState::Sealed);
            state.request_cancel();
        }).unwrap_err();
        assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
        for book in [restricted.snapshot(),ledger.snapshot()] {
            assert_eq!(book.state,LedgerState::Sealed);
            assert_eq!((book.used,book.pending),(book.exit,0));
        }
    }
}
