//! 在冻结经过目录中按行程和开部归属读取解析曲段。
use super::super::visit_input::VisitInput;
use super::{MeasureCost, PublishedWireLength, WireLengthScope as Scope, entry, source::Source};
use crate::{
    PublishedWireSourceOrder, PublishedWireVisitReport, RegionComponentLocation as Hit, WireSourceSpan, WireSourceVisit,
    algebraic::AlgebraicBoundaryPieceView, error::{capacity_error, observe_at, rejected},
};
use core::{mem::size_of, ops::Range};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};

/// 范围和选择条件在本次计算中保持不变。证据绑定到整个对象的身份。
pub(super) struct Window<'a> {
    pub(super) order: VisitInput<'a>,
    pub(super) rows: Range<usize>,
    scope: Scope,
}

impl<'a> Window<'a> {
    pub(super) fn new(
        order: impl Into<VisitInput<'a>>, rows: Range<usize>, scope: Scope, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let error = |code| Error { code, stage: Some(ErrorStage::InputValidation), input_index: None };
        if rows.start > rows.end { return Err(error(ErrorCode::ContractMismatch)); }
        let order = order.into();
        if rows.end > order.len() || !order.valid(scope) { return Err(error(ErrorCode::ResultIndexOutOfRange)); }
        Ok(Self { order, rows, scope })
    }

    fn measure(&self, requested: u32, cancel: CancellationToken<'_>, outer: u64)
        -> Result<(PublishedWireLength, MeasureCost)>
    {
        let (words, cost) = entry::measure(Source::Visits(self), requested, cancel, outer)?;
        Ok((PublishedWireLength(words), cost))
    }

    /// 只有已读到的有效行可以被排除。目录缺项不能当作零长度。
    pub(super) fn selected(&self, i: usize) -> Result<Option<AlgebraicBoundaryPieceView<'_>>> {
        let pos = self.rows.start.checked_add(i).ok_or_else(capacity_error)?;
        if pos >= self.rows.end { return Err(rejected()); }
        let v = self.order.get(pos).ok_or_else(rejected)?;
        Ok(self.scope.includes(v.location).then_some(v.curve))
    }
}

/// 按既有代数积分控制另计查询、读取有向行和解码原分段的活动量。
pub(super) fn control(outer: u64) -> Result<u64> {
    let local = size_of::<(
        [Result<Window<'_>>; 4], [VisitInput<'_>; 4], [Range<usize>; 12], [Scope; 5], [Hit<'_>; 10],
        [Option<WireSourceVisit<'_>>; 4], [Option<WireSourceSpan<'_>>; 5],
        [Result<Option<AlgebraicBoundaryPieceView<'_>>>; 3], [Result<(PublishedWireLength, MeasureCost)>; 4],
        [&[u32]; 20], [&[u64]; 8], [usize; 92], [u32; 24], [u64; 24],
    )>() as u64;
    outer.checked_add(local).ok_or_else(capacity_error)
}

impl PublishedWireSourceOrder<'_> {
    /// @brief 累计本次行程选中开部的解析长度，反向重走也计正长。
    /// @pre outer 覆盖调用方控制，编号取自本次经过表与绑定的连通查询。
    /// @post 整份长度的区间宽度至多 2^-requested nm。取消或失败不交付部分和。
    /// @complexity 每轮至多 N 次有向经过读取，另按选中片的数值积分计，无逐行缓存。
    /// @thread_safety 只读借用目录和分段，结果不持有访问源的引用。
    pub fn measure_length(
        &self, rows: Range<usize>, scope: Scope, requested: u32, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<(PublishedWireLength, MeasureCost)> {
        Window::new(self, rows, scope, cancel)?.measure(requested, cancel, outer)
    }
}

impl PublishedWireVisitReport {
    /// @brief 在本报告的半开经过范围内，按开部归属累计解析长度。
    /// @pre outer 已扣除报告本体、全部独占缓冲和当前取消状态。空范围仍核分量。
    /// @post 反向同样计正长，不跨行补段。长度区间宽度至多 2^-requested nm。
    /// @complexity 每轮最多按经过读取 N 行，另计选中片积分、位长与声明二分查找。
    /// @thread_safety 同步只读，返回值自持。失败不交付部分结果。
    pub fn measure_length(
        &self, rows: Range<usize>, scope: Scope, requested: u32, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<(PublishedWireLength, MeasureCost)> {
        Window::new(self, rows, scope, cancel)?.measure(requested, cancel, outer)
    }
}
