//! 两批异宽材料的正则布尔成品边及其原始来源。
use crate::{AlgebraicBoundaryPieceView, AlgebraicRegion, CancellationToken, RegionBooleanOperation, Result, RoundSupport};
use core::mem::size_of;
use cosmos_region_boundary_checker::PublishedRoundBooleanTrace;
pub use cosmos_region_boundary_checker::{RoundBooleanSpan, RoundBoundarySources};

/// 自持的布尔成品和与其绑定的有向边界来源。
pub struct RoundBooleanTrace(pub(crate) PublishedRoundBooleanTrace);

impl RoundBooleanTrace {
    pub fn is_empty(&self) -> bool { self.boundary_piece_count() == 0 }
    pub fn boundary_piece_count(&self) -> usize { self.0.region().piece_count() }
    pub fn boundary_walk_count(&self) -> usize { self.0.region().general_walk_count().unwrap_or(0) }

    /// 借读成品规范片所属游走及后继，越界返回 None。
    pub fn boundary_piece_topology(&self,piece:usize) -> Option<(usize,usize)> {
        self.0.region().piece_topology(piece)
    }

    /// 规范片以成品材料在左为正向。
    pub fn boundary_piece_view(&self,piece:usize) -> Option<AlgebraicBoundaryPieceView<'_>> {
        self.0.region().piece_view(piece)
    }

    /// 当前规范片上有向子片的个数，内部划分点可以保留。
    pub fn span_count(&self,piece:usize) -> Option<usize> { self.0.span_count(piece) }

    /// 按规范片方向读第 index 个子片及其双侧原号。编号从零起算，越界返回 None。
    pub fn span(&self,piece:usize,index:usize) -> Option<RoundBooleanSpan<'_>> {
        self.0.span(piece,index)
    }

    /// 移出已核成品并释放来源目录。可继续定位和参加布尔。
    pub fn into_region(self) -> AlgebraicRegion { AlgebraicRegion(self.0.into_region()) }
}

/// @brief 对两批异宽材料执行一次二维正则布尔并追溯成品边界。
/// @pre 输入、空集和错误原号同 [crate::boolean_round_supports]。差为左减右。
/// @post 仅保留在该段发生真实批边界跳变的来源。反向表示输入侧材料在成品有向边的右方。
/// @complexity 除原布尔外，按实际原子、顶点与经过线性处理，另对相关经过排序。
/// @thread_safety 同一次调用只读借用两个切片。预算、容量、精确核验失败或取消均无部分交付。
pub fn trace_round_boolean(
    left: &[RoundSupport], right: &[RoundSupport], operation: RegionBooleanOperation,
) -> Result<RoundBooleanTrace> {
    trace_round_boolean_with_cancel(left,right,operation,CancellationToken::empty())
}

/// 可取消的有向成品边界追溯，区域与来源共同接受最终取消观察。
pub fn trace_round_boolean_with_cancel(
    left: &[RoundSupport], right: &[RoundSupport], operation: RegionBooleanOperation, cancel: CancellationToken<'_>,
) -> Result<RoundBooleanTrace> {
    trace_with_outer([left, right], operation, cancel, 0)
}

/// C 与 Rust 共同使用同一组排列控制和发布对象。输入与取消状态由内层重计。
pub(crate) fn trace_with_outer(
    input: [&[RoundSupport]; 2], operation: RegionBooleanOperation, cancel: CancellationToken<'_>, outer: u64,
) -> Result<RoundBooleanTrace> {
    let control = size_of::<(
        [[&[RoundSupport];2];4], [CancellationToken<'_>;4], [RegionBooleanOperation;4],
        [Result<RoundBooleanTrace>;4], [Result<PublishedRoundBooleanTrace>;4], [u64;4],
    )>();
    let outer = crate::bridge::with_control(outer, control)?;
    cosmos_region_boundary_checker::trace_round_batches_boolean(input, operation, cancel, outer)
        .map(RoundBooleanTrace)
}
