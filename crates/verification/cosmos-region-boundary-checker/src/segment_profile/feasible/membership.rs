//! 把可行或最优时刻定位回同一张原图。借给调用方的位置不包含临时行号或分量缓存。

use super::{FeasibleInterval, FeasibleParameters, FeasibleWindow, domain::Domain, minimum::PointMinimum};
use super::super::{ClearanceEvent, ClearanceLocation, map::{self, Coordinate, Path}};
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::{cmp::Ordering::{self, Equal, Greater, Less}, mem::{size_of, size_of_val}};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::shared_query_control_cost;
use cosmos_region_boundary::clearance_window;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

impl<S: Path> FeasibleParameters<'_,S> {
    /// 只定位当前可行集的成员。原行程内的不可行时刻返回 None。
    pub fn locate(&self, t: S::Parameter) -> Result<Option<ClearanceLocation<'_,S>>> {
        self.locate_with_cancel(t,CancellationToken::empty())
    }

    /// @brief 按实值定位并返回原图事件或开区间。可继续读取原位置和目标状态。
    /// @pre 参数在原行程域内，同步只读借用。即使当前集合为空仍检查原路径范围。
    /// @post 域外为输入错误。开端及不可行点返回 None，取消或错误不交付。
    /// @complexity H 个原事件和 R 个分量，O(log(H+1)+log(R+1)) 次比较，一份受控暂存。
    pub fn locate_with_cancel(
        &self, t: S::Parameter, cancel: CancellationToken<'_>,
    ) -> Result<Option<ClearanceLocation<'_,S>>> {
        query(self,t,cancel)
    }
}

impl<S: Path> FeasibleWindow<'_,S> {
    /// 定位属于窗口内可行分量的时刻。保留原图坐标，不移动到窗口边界。
    pub fn locate(&self, t: S::Parameter) -> Result<Option<ClearanceLocation<'_,S>>> {
        self.locate_with_cancel(t,CancellationToken::empty())
    }

    /// @brief 只认裁剪后仍包含的时刻，窗口与原图共同保持只读。
    /// @pre 参数在实际原行程域内。出发和返回是两个时刻。
    /// @post 原域内但不在当前分量时返回 None，域外报错，失败无部分位置。
    /// @complexity H 个原事件、R 个窗口分量，O(log(H+1)+log(R+1)) 次比较，常数空间。
    pub fn locate_with_cancel(
        &self, t: S::Parameter, cancel: CancellationToken<'_>,
    ) -> Result<Option<ClearanceLocation<'_,S>>> {
        query(self,t,cancel)
    }
}

impl<S: Path,const N: usize> PointMinimum<'_,S,N> {
    /// 仅定位真正达到距离下确界的时刻。未达到时没有任何可命中位置。
    pub fn locate(&self, t: S::Parameter) -> Result<Option<ClearanceLocation<'_,S>>> {
        self.locate_with_cancel(t,CancellationToken::empty())
    }

    /// @brief 从最优分量核实成员身份，再交付同图位置。圆心常值仍遵守实际开闭端。
    /// @pre 按原路径解释 t，结果继续只读借用同一原图。
    /// @post 非最优、不可行或未达值的极限返回 None。域外、失败或取消不交付。
    /// @complexity H 个原事件、R 个最优分量，O(log(H+1)+log(R+1)) 次比较，常数空间。
    pub fn locate_with_cancel(
        &self, t: S::Parameter, cancel: CancellationToken<'_>,
    ) -> Result<Option<ClearanceLocation<'_,S>>> {
        query(self,t,cancel)
    }
}

// 查询方没有传入另一张图或替换分量表的入口。原域已经计量全域和窗口。
trait Selection<S: Path> {
    fn domain(&self) -> Domain<'_,S>;
    fn count(&self) -> usize;
    fn interval(&self, i: usize) -> Option<FeasibleInterval<S::Parameter>>;
    fn extra(&self) -> usize { 0 }
}

impl<S: Path> Selection<S> for FeasibleParameters<'_,S> {
    fn domain(&self) -> Domain<'_,S> { Domain::Full(self) }
    fn count(&self) -> usize { self.len() }
    fn interval(&self, i: usize) -> Option<FeasibleInterval<S::Parameter>> { self.get(i) }
}

impl<S: Path> Selection<S> for FeasibleWindow<'_,S> {
    fn domain(&self) -> Domain<'_,S> { Domain::Window(self) }
    fn count(&self) -> usize { self.len() }
    fn interval(&self, i: usize) -> Option<FeasibleInterval<S::Parameter>> { self.get(i) }
}

impl<S: Path,const N: usize> Selection<S> for PointMinimum<'_,S,N> {
    fn domain(&self) -> Domain<'_,S> { self.domain }
    fn count(&self) -> usize { self.len() }
    fn interval(&self, i: usize) -> Option<FeasibleInterval<S::Parameter>> { self.get(i) }
    fn extra(&self) -> usize { size_of_val(self) }
}

fn budget<S: Path>(set: &impl Selection<S>, cancel: CancellationToken<'_>) -> Result<ResourceLedger> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    let bytes = set.domain().borrowed(cancel)?.checked_add(set.extra() as u64).ok_or_else(capacity_error)?;
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    let local = size_of::<(
        [Result<Option<ClearanceLocation<'_,S>>>; 10], [ClearanceEvent<'_,S::Parameter>; 10],
        [Option<FeasibleInterval<S::Parameter>>; 12], [S::Parameter; 32], [Domain<'_,S>; 8],
        [usize; 112], [Error; 24], [CancellationToken<'_>; 24],
    )>() as u64;
    let shared = shared_query_control_cost::<u64>()?.checked_mul(2).ok_or_else(capacity_error)?;
    let fixed = S::Parameter::controls(local.checked_add(shared).ok_or_else(capacity_error)?)?;
    ResourceLedger::new(bytes,fixed,WORKING_SET_LIMIT,WORKING_SET_LIMIT)
}

fn query<'a,S: Path>(
    set: &'a impl Selection<S>, t: S::Parameter, cancel: CancellationToken<'_>,
) -> Result<Option<ClearanceLocation<'a,S>>> {
    let ledger = budget(set,cancel)?;
    publish(set,t,&ledger,cancel,|| {})
}

fn publish<'a,S: Path>(
    set: &'a impl Selection<S>, t: S::Parameter, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<Option<ClearanceLocation<'a,S>>> {
    let result = member(set,t,ledger,cancel);
    ledger.seal()?;
    let verified = result?;
    before_commit();
    observe_at(cancel,ErrorStage::Commit)?;
    Ok(verified)
}

fn member<'a,S: Path>(
    set: &'a impl Selection<S>, t: S::Parameter, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<ClearanceLocation<'a,S>>> {
    let mut words = BudgetedScratch::try_allocate_filled(ledger,S::Parameter::words()?,0u32,cancel)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    // 原图域检查必须在空集、未达值或窗口排除的任何捷径之前。
    let position = map::position_in(set.domain().map(),t,words.as_mut_slice(),cancel)?;
    let mut compare = |p: S::Parameter| p.compare_in(t,words.as_mut_slice(),cancel);
    let stage = ErrorStage::CandidateConstruction;
    observe_at(cancel,stage)?;
    let cut = clearance_window::partition(set.count(),|i| {
        Ok(compare(set.interval(i).ok_or_else(rejected)?.lower())? == Greater)
    },cancel).map_err(cancel_at(stage))?;
    let stage = ErrorStage::CandidateValidation;
    observe_at(cancel,stage)?;
    let hit = verify(set,cut,compare).map_err(cancel_at(stage))?;
    Ok(hit.then_some(position))
}

/// @brief 核对首个下端严格大于 t 的下标，并直接判定左邻分量的两端。
/// @pre 极大非空分量严格有序，比较回调与原图参数 t 绑定。
/// @post 共享开界必在两侧都被排除。错误切口不能冒充未命中。常数次受控比较。
fn verify<S: Path>(
    set: &impl Selection<S>, cut: usize, mut compare: impl FnMut(S::Parameter) -> Result<Ordering>,
) -> Result<bool> {
    require(cut <= set.count())?;
    if cut < set.count() {
        require(compare(set.interval(cut).ok_or_else(rejected)?.lower())? == Greater)?;
    }
    let Some(i) = cut.checked_sub(1) else { return Ok(false); };
    let run = set.interval(i).ok_or_else(rejected)?;
    let low = compare(run.lower())?;
    require(low != Greater)?;
    let high = compare(run.upper())?;
    Ok((low == Less || low == Equal && run.includes_lower())
        && (high == Greater || high == Equal && run.includes_upper()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::{
        ClearanceParameter, ClearanceObstacle, ClearanceRule, ClearanceSupport, publish_segment_obstacle_map,
    };
    use core::ops::Bound::{Included,Unbounded};
    use cosmos_foundation::{CancellationState,ErrorCode};
    use cosmos_pointset_checker::{Point,RawPoint32};
    use cosmos_runtime::LedgerState;

    fn p(x: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,0)).unwrap() }

    #[test]
    fn the_cut_immediately_after_an_equal_lower_bound_is_mandatory() {
        let token = CancellationToken::empty();
        let target = ClearanceObstacle { support:ClearanceSupport::Point(p(2)),threshold_nm:0 };
        let map = publish_segment_obstacle_map([p(0),p(4)],&[target],token,0).unwrap();
        let set = map.feasible(&[ClearanceRule::StrictlyGreater]).unwrap();
        let ledger = budget(&set,token).unwrap();
        let t = ClearanceParameter::from_ratio(1,2).unwrap();
        crate::segment_profile::entry::with_workspace(&ledger,token,|work| {
            let mut check = |i| verify(&set,i,|x| work.compare(x.0,t.0));
            assert!(!check(2)?);
            for i in [0,1,3,usize::MAX] {
                assert_eq!(check(i).unwrap_err().code,ErrorCode::CandidateRejected);
            }
            Ok(())
        }).unwrap();
        ledger.seal().unwrap();
    }

    #[test]
    fn the_window_and_optimum_share_the_original_map_and_only_one_numeric_workspace() {
        let map = publish_segment_obstacle_map([p(0),p(4)],&[],CancellationToken::empty(),0).unwrap();
        let set = map.feasible(&[]).unwrap();
        let t = ClearanceParameter::from_ratio(1,2).unwrap();
        let view = set.within(Included(t),Unbounded).unwrap();
        let best = view.nearest_to(p(2)).unwrap().unwrap();
        let state = CancellationState::new();
        let token = state.token();
        let ledger = budget(&best,token).unwrap();
        let snap = ledger.snapshot();
        let bytes = Domain::Full(&set).borrowed(token).unwrap()
            + (size_of_val(&view)+size_of_val(&best)) as u64;
        assert_eq!(snap.borrowed,bytes);
        let limit = bytes+snap.exit;
        let limited = ResourceLedger::new(bytes,snap.exit,limit,limit).unwrap();
        let err = publish(&best,t,&limited,token,|| panic!("不得提交")).err().unwrap();
        assert_eq!(err.code,ErrorCode::BudgetExceeded);
        let err = publish(&best,t,&ledger,token,|| {
            assert_eq!(ledger.snapshot().state,LedgerState::Sealed);
            state.request_cancel();
        }).err().unwrap();
        assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
        let once = 4*ClearanceParameter::words().unwrap() as u64;
        assert!((limit+once..limit+2*once).contains(&ledger.snapshot().high_water));
        for book in [limited.snapshot(),ledger.snapshot()] {
            assert_eq!(book.state,LedgerState::Sealed);
            assert_eq!((book.used,book.pending),(book.exit,0));
        }
    }
}
