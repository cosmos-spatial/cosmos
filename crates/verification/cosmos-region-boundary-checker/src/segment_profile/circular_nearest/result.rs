//! 有向圆行程的全部最近位置。每个闭分量均使用已验半角图参数。

use super::{directions::compare, super::{ArcFeasibleInterval, ClearanceFeet, ClearancePoint, ClearanceSupport, map::feet}};
use crate::arc_profile::{self, ArcClearanceParameter as Time};
use crate::error::{cancel_at, capacity_error, observe_at, rejected};
use core::{cmp::Ordering::{Greater, Less}, mem::size_of};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_region_boundary::arc_profile::{CircularSource, Query};
use cosmos_runtime::ResourceLedger;

/// 单个普通有向弧或一整周到一个闭支撑的全部全局最近参数。按值保存，保留首尾身份。
pub struct CircularNearestPositions {
    query: Query,
    end: Time,
    runs: [ArcFeasibleInterval; 6],
    len: usize,
}

impl CircularNearestPositions {
    pub(super) fn empty(query: Query) -> Result<Self> {
        let [start,end] = arc_profile::endpoints(query.source())?;
        let unused = ArcFeasibleInterval::clipped((start,true),(start,true));
        Ok(Self { query,end,runs:[unused;6],len:0 })
    }

    pub(super) fn push(&mut self, a: Time, b: Time) -> Result<()> {
        *self.runs.get_mut(self.len).ok_or_else(rejected)? = ArcFeasibleInterval::clipped((a,true),(b,true));
        self.len += 1;
        Ok(())
    }

    pub fn source(&self) -> CircularSource { self.query.source() }
    pub fn target(&self) -> ClearanceSupport { self.query.target() }
    /// 最大闭分量数。孤立参数独占一个分量。
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    pub fn get(&self, index: usize) -> Option<ArcFeasibleInterval> { self.runs[..self.len].get(index).copied() }
    pub fn iter(&self) -> impl ExactSizeIterator<Item = ArcFeasibleInterval> + '_ {
        self.runs[..self.len].iter().copied()
    }

    /// 只有全局最小值的达值时刻才有足点集。未命中返回 None，越出原弧返回错误。
    pub fn at(&self, t: Time) -> Result<Option<ClearanceFeet>> {
        self.at_with_cancel(t,CancellationToken::empty())
    }

    /// @brief 按原图的真实参数实值判定成员，保留该位置的所有最近足点。
    /// @post 一周首尾分别判定。按值交付，解码错误、取消或超界不返回部分几何。
    /// @complexity 至多六个闭分量，一次足点核验。工作区仅在调用内顺序独占。
    pub fn at_with_cancel(&self, t: Time, cancel: CancellationToken<'_>) -> Result<Option<ClearanceFeet>> {
        observe_at(cancel,ErrorStage::InputValidation)?;
        let extra = size_of::<(
            Self, [ArcFeasibleInterval; 6], [Time; 12], [Result<Option<ClearanceFeet>>; 6],
        )>() as u64;
        // 在核对实际末图之前只使用圆行程的控制费，不能展开或投影域外参数。
        let basis = ClearancePoint::on_circular(self.source(),self.end);
        let ledger = basis.ledger(feet::controls().checked_add(extra).ok_or_else(capacity_error)?,cancel)?;
        let result = self.contains(t,&ledger,cancel).and_then(|hit| {
            if !hit { return Ok(None); }
            let point = ClearancePoint::on_circular(self.source(),t);
            feet::checked(point,self.target(),&ledger,cancel).map(Some)
        });
        ledger.seal()?;
        let result = result?;
        observe_at(cancel,ErrorStage::Commit)?;
        Ok(result)
    }

    fn contains(&self, t: Time, ledger: &ResourceLedger, cancel: CancellationToken<'_>) -> Result<bool> {
        let stage = ErrorStage::InputValidation;
        arc_profile::with_workspace(ledger,cancel,|work| {
            // Time 已在统一四图域内，源的起点恒为首图零，额外检查实际末端即可。
            if compare(t,self.end,work).map_err(cancel_at(stage))? == Greater {
                return Err(Error { code:ErrorCode::ContractMismatch, stage:Some(stage), input_index:None });
            }
            observe_at(cancel,ErrorStage::CandidateValidation)?;
            for run in self.iter() {
                if compare(t,run.lower(),work)? == Less { return Ok(false); }
                if compare(t,run.upper(),work)? != Greater { return Ok(true); }
            }
            Ok(false)
        }).map_err(cancel_at(ErrorStage::CandidateValidation))
    }
}
