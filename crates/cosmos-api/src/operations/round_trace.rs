//! 追溯规范边界的正长子片由哪些原始材料形成。
use crate::{AlgebraicBoundaryPieceView, AlgebraicRegion, CancellationToken, Result, RoundSupport};
use core::mem::size_of;
use cosmos_region_boundary_checker::PublishedRoundUnionTrace;
pub use cosmos_region_boundary_checker::RoundBoundarySpan;

/// 解析并集及其来源目录。目录在构造时与区域绑定，消费后可单独保留区域。
pub struct RoundUnionTrace(pub(crate) PublishedRoundUnionTrace);

impl RoundUnionTrace {
    pub fn is_empty(&self) -> bool { self.boundary_piece_count() == 0 }
    pub fn boundary_piece_count(&self) -> usize { self.0.region().piece_count() }
    pub fn boundary_walk_count(&self) -> usize { self.0.region().general_walk_count().unwrap_or(0) }

    /// 取得规范片所属的闭游走和后继片号，越界为 None。
    pub fn boundary_piece_topology(&self, piece: usize) -> Option<(usize,usize)> {
        self.0.region().piece_topology(piece)
    }

    /// 原并集的完整规范片。保留材料在左的方向。
    pub fn boundary_piece_view(&self, piece: usize) -> Option<AlgebraicBoundaryPieceView<'_>> {
        self.0.region().piece_view(piece)
    }

    /// 按该规范片的方向排列的子片数。片号越界为 None。
    pub fn span_count(&self, piece: usize) -> Option<usize> { self.0.span_count(piece) }

    /// 子片号在当前规范片内从零开始。精确几何和全部原号只读借用自此结果。
    pub fn span(&self, piece: usize, index: usize) -> Option<RoundBoundarySpan<'_>> {
        self.0.span(piece, index)
    }

    /// 释放来源目录，直接移动完整区域。后续布尔产生的新片没有本次目录中的片号。
    pub fn into_region(self) -> AlgebraicRegion { AlgebraicRegion(self.0.into_region()) }
}

/// @brief 在同一次精确并集中记录外露边界子片的全部原号。含孔边，排除只有端点接触的来源。
/// @pre 两端闭合、零宽与非法支撑的处理同 [crate::union_round_supports]，原号从零开始。
/// @return 输入可先释放。空批合法。取消、预算、容量及核验失败时不返回任何一部分。
/// @complexity 除共同排列外，按实际原子、顶点和经过线性处理，并对外露经过排序。
/// @thread_safety 输入在调用中只读，区域与目录共同持有，读视图不分配且不能越过结果寿命。
pub fn trace_round_union(input: &[RoundSupport]) -> Result<RoundUnionTrace> {
    trace_round_union_with_cancel(input, CancellationToken::empty())
}

/// 追溯异宽并集的可取消版本，提交前观察取消时区域和来源均不交付。
pub fn trace_round_union_with_cancel(
    input: &[RoundSupport], cancel: CancellationToken<'_>,
) -> Result<RoundUnionTrace> {
    let outer = size_of::<(
        [&[RoundSupport]; 4], [CancellationToken<'_>; 4], [u64; 4],
        [Result<RoundUnionTrace>; 4], [Result<PublishedRoundUnionTrace>; 4],
    )>() as u64;
    cosmos_region_boundary_checker::trace_published_round_union(input, cancel, outer).map(RoundUnionTrace)
}
