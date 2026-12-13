//! 最近位置用原行程参数表示。参数集和每个参数处的全部目标足点一起描述最近点对。

use super::super::{
    ClearanceFeet, ClearanceParameter, ClearancePoint, ClearanceSupport, SegmentInterval, entry, map::feet,
};
use crate::error::{cancel_at, capacity_error, observe_at, rejected};
use core::{cmp::Ordering::{Greater, Less}, mem::size_of};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::segment_profile::{Parameter, Query};
use cosmos_runtime::ResourceLedger;

/// 一条直段对单个闭支撑的全部全局最近位置。非空，自持，按原参数递增。
/// 孤立位置为单点闭区间。静止路径保留所有时刻，目标圆周不带填充。
pub struct SegmentNearestPositions {
    query: Query,
    runs: [SegmentInterval; 5],
    len: usize,
}

impl SegmentNearestPositions {
    pub(super) fn empty(query: Query) -> Self {
        let zero = (ClearanceParameter(Parameter::ratio(0,1)), true);
        Self { query, runs: [SegmentInterval::clipped(zero,zero); 5], len: 0 }
    }

    /// 仅供已核验的等号分段和获胜序列使用。按原参数顺序追加最大闭分量。
    pub(super) fn push(&mut self, a: ClearanceParameter, b: ClearanceParameter) -> Result<()> {
        *self.runs.get_mut(self.len).ok_or_else(rejected)? = SegmentInterval::clipped((a,true),(b,true));
        self.len += 1;
        Ok(())
    }

    pub fn source(&self) -> [Point; 2] { self.query.path() }
    pub fn target(&self) -> ClearanceSupport { self.query.target() }
    /// 最大闭分量数。每个分量可能含无穷多个最近位置。
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    pub fn get(&self, index: usize) -> Option<SegmentInterval> { self.runs[..self.len].get(index).copied() }
    pub fn iter(&self) -> impl ExactSizeIterator<Item = SegmentInterval> + '_ {
        self.runs[..self.len].iter().copied()
    }

    /// 命中最近参数集时给出该处全部足点。其他合法位置返回 None。
    pub fn at(&self, t: ClearanceParameter) -> Result<Option<ClearanceFeet>> {
        self.at_with_cancel(t, CancellationToken::empty())
    }

    /// @brief 以精确参数实值判定成员，按原支撑解码足点和真实源位置。
    /// @post 同一参数的不同根式编码等价。失败或取消不交付，返回值可脱离本结果保存。
    /// @complexity 至多十次区间端点比较和一次足点查询，同一账目内顺序借用独占字区。
    pub fn at_with_cancel(
        &self, t: ClearanceParameter, cancel: CancellationToken<'_>,
    ) -> Result<Option<ClearanceFeet>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let point = ClearancePoint::on_segment(self.source(),t);
        let extra = size_of::<(
            Self, [SegmentInterval; 6], [ClearanceParameter; 8], [Result<Option<ClearanceFeet>>; 6],
        )>() as u64;
        let ledger = point.ledger(feet::controls().checked_add(extra).ok_or_else(capacity_error)?,cancel)?;
        let result = self.contains(t,&ledger,cancel).and_then(|hit| {
            if !hit { return Ok(None); }
            feet::checked(point,self.target(),&ledger,cancel).map(Some)
        });
        ledger.seal()?;
        let result = result?;
        observe_at(cancel, ErrorStage::Commit)?;
        Ok(result)
    }

    fn contains(
        &self, t: ClearanceParameter, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<bool> {
        let stage = ErrorStage::CandidateValidation;
        observe_at(cancel,stage)?;
        entry::with_workspace(ledger,cancel,|work| {
            for run in self.iter() {
                if work.compare(t.0,run.lower().0)? == Less { return Ok(false); }
                if work.compare(t.0,run.upper().0)? != Greater { return Ok(true); }
            }
            Ok(false)
        }).map_err(cancel_at(stage))
    }
}
