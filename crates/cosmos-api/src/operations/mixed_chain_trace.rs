//! 有序加工成品边界的几何来源与两侧赋值。
use crate::{AlgebraicBoundaryPieceView, AlgebraicRegion, CancellationToken, MixedRegionInstruction, RegionRef, Result};
use core::mem::{size_of, size_of_val};
use cosmos_region_boundary_checker::{PublishedMixedChainTrace, trace_published_mixed_chain};
pub use cosmos_region_boundary_checker::{RegionChainSide, RegionChainSource, RegionChainSpan, RegionChainWrite};

/// 有序链的最终材料及逐段绑定的来源。读取无需保留输入区域或调用工作区。
pub struct MixedRegionChainTrace(pub(crate) PublishedMixedChainTrace);

impl MixedRegionChainTrace {
    pub fn is_empty(&self) -> bool { self.boundary_piece_count() == 0 }
    pub fn boundary_piece_count(&self) -> usize { self.0.region().piece_count() }
    pub fn boundary_walk_count(&self) -> usize { self.0.region().general_walk_count().unwrap_or(0) }

    /// 成品规范片所属游走及后继。越界返回 None。
    pub fn boundary_piece_topology(&self, piece: usize) -> Option<(usize, usize)> {
        self.0.region().piece_topology(piece)
    }

    /// 借读实际成品边，沿片的方向材料在左。
    pub fn boundary_piece_view(&self, piece: usize) -> Option<AlgebraicBoundaryPieceView<'_>> {
        self.0.region().piece_view(piece)
    }

    /// 一条规范边可能有不同来源。相同来源的相邻子段也允许保留辅助切口。
    pub fn span_count(&self, piece: usize) -> Option<usize> { self.0.span_count(piece) }

    /// 沿第 piece 条边读第 index 个正长子段，两个编号均从零起。越界返回 None。
    pub fn span(&self, piece: usize, index: usize) -> Option<RegionChainSpan<'_>> {
        self.0.span(piece, index)
    }

    /// 移出自持结果区域，同时释放追溯目录。
    pub fn into_region(self) -> AlgebraicRegion { AlgebraicRegion(self.0.into_region()) }
}

/// @brief 执行 [crate::evaluate_mixed_region_chain] 并记录每个有向边界子段的来源和开面求值。
/// @pre 位置零为并入种子，位置 i+1 是指令下标 i。重复位置分别记录。
/// @post 按输入位置严格递增列出正长重合边及方向。双侧最后一次强制赋值独立于来源，
/// 后续有效异或按奇偶解释。两侧同深度仍可有边界。空材料没有记录。
/// @complexity 除有序选面外，每周期按指令数对数查找，按成品真实经过、来源及其排序计费。
/// @thread_safety 同步只读，暂存私有。失败不交付部分结果，成功结果自持。
pub fn trace_mixed_region_chain<'a>(
    seed: impl Into<RegionRef<'a>>, steps: &[MixedRegionInstruction<'a>],
) -> Result<MixedRegionChainTrace> {
    trace_mixed_region_chain_with_cancel(seed, steps, CancellationToken::empty())
}

/// 可取消的有序来源追溯。成功时同时移交材料、目录及必要精确切点。
pub fn trace_mixed_region_chain_with_cancel<'a>(
    seed: impl Into<RegionRef<'a>>, steps: &[MixedRegionInstruction<'a>], cancel: CancellationToken<'_>,
) -> Result<MixedRegionChainTrace> {
    trace_with_outer(seed, steps, cancel, 0)
}

/// 有序追溯统一准入。外部驻留已除去下层会重计的借用并集、实际指令及取消状态。
pub(crate) fn trace_with_outer<'a>(
    seed: impl Into<RegionRef<'a>>, steps: &[MixedRegionInstruction<'a>], cancel: CancellationToken<'_>, outer: u64,
) -> Result<MixedRegionChainTrace> {
    let items = super::region_batch::mixed_inputs(seed, steps, cancel)?;
    let fixed = size_of::<(
        [RegionRef<'_>; 4], [MixedRegionInstruction<'_>; 3], [&[MixedRegionInstruction<'_>]; 4],
        [CancellationToken<'_>; 4], [Result<MixedRegionChainTrace>; 3], [Result<PublishedMixedChainTrace>; 2],
        [usize; 8],
    )>();
    let fixed = crate::bridge::with_control(outer, fixed)?;
    trace_published_mixed_chain(items, cancel, size_of_val(steps) as u64, fixed).map(MixedRegionChainTrace)
}
