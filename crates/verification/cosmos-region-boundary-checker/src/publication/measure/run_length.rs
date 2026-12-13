//! 连续部分按单次查询计长，跨缝的两段共用工作精度和总宽度。
use super::{MeasureCost, PublishedWireLength, entry, source::Source, visits};
use crate::{
    PublishedWireSourceRuns, algebraic::AlgebraicBoundaryPieceView, error::{capacity_error, observe_at, rejected},
};
use core::{mem::size_of, ops::Range};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};

/// 证据绑定到此请求。目录和结果号确定唯一冻结范围，另记正长行总数。
pub(super) struct Run<'a> {
    pub(super) runs: &'a PublishedWireSourceRuns<'a>,
    index: usize,
    pub(super) count: usize,
}

impl<'a> Run<'a> {
    pub(super) fn new(
        runs: &'a PublishedWireSourceRuns<'a>, index: usize, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        if index >= runs.len() {
            return Err(Error {
                code: ErrorCode::ResultIndexOutOfRange, stage: Some(ErrorStage::InputValidation), input_index: None,
            });
        }
        let [first, second] = runs.row_ranges(index).ok_or_else(rejected)?;
        let count = first.len().checked_add(second.len()).ok_or_else(capacity_error)?;
        Ok(Self { runs, index, count })
    }

    /// 正长行逐行读一次，孤点不进入此路径。两段的衔接不产生额外几何。
    pub(super) fn piece(&self, i: usize) -> Result<AlgebraicBoundaryPieceView<'_>> {
        if i >= self.count { return Err(rejected()); }
        let [first, second] = self.runs.row_ranges(self.index).ok_or_else(rejected)?;
        let row = if i < first.len() {
            first.start.checked_add(i)
        } else {
            second.start.checked_add(i-first.len())
        }.ok_or_else(capacity_error)?;
        Ok(self.runs.order().get(row).ok_or_else(rejected)?.curve)
    }
}

/// 保留借回有向经过的控制量，再加入本项绑定和两个实际行范围。
pub(super) fn control(outer: u64) -> Result<u64> {
    let extra = size_of::<(
        [Result<Run<'_>>; 4], [Option<[Range<usize>;2]>; 6], [Option<[usize;2]>; 4],
        [&PublishedWireSourceRuns<'_>; 6], [usize; 20],
    )>() as u64;
    visits::control(outer)?.checked_add(extra).ok_or_else(capacity_error)
}

impl PublishedWireSourceRuns<'_> {
    /// @brief 指定连续部分的总长，结果与原输入解除借用。
    /// @pre outer 为调用者控制与包装差额。index 属于此已核目录。
    /// @post 以两段共同封存的非负区间验宽，孤点精确为零。取消或错误无部分结果。
    /// @complexity 每轮按本项实际正长行数读取，逐行二分及积分，无整段复制。
    /// @thread_safety 仅同步只读借用当前目录和原有向经过。
    pub fn measure_length(
        &self, index: usize, requested: u32, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<(PublishedWireLength, MeasureCost)> {
        let run = Run::new(self, index, cancel)?;
        let (words, cost) = entry::measure(Source::Run(&run), requested, cancel, outer)?;
        Ok((PublishedWireLength(words), cost))
    }
}
