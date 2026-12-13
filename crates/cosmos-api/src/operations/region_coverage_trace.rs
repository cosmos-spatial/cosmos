//! 在同一次批量覆盖计算中追溯结果边界上的层数和输入真边。
use crate::{AlgebraicBoundaryPieceView, AlgebraicRegion, CancellationToken, RegionCoverage, RegionRef, Result};
use core::mem::{size_of, size_of_val};
use cosmos_region_boundary_checker::{PublishedRegionCoverageTrace, trace_published_region_coverage};
pub use cosmos_region_boundary_checker::{RegionCoverageSource, RegionCoverageSpan};

/// 批量覆盖材料及逐段绑定的来源。读取无需保留输入区域或调用工作区。
pub struct RegionCoverageTrace(pub(crate) PublishedRegionCoverageTrace);

impl RegionCoverageTrace {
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
    pub fn span(&self, piece: usize, index: usize) -> Option<RegionCoverageSpan<'_>> {
        self.0.span(piece, index)
    }

    /// 移出自持结果区域，同时释放追溯目录。
    pub fn into_region(self) -> AlgebraicRegion { AlgebraicRegion(self.0.into_region()) }
}

/// @brief 同 [crate::region_coverage]，同时给出成品边界每段两侧的层数和全部共段来源。
/// @pre 输入位置、覆盖规则及阈值要求同批量覆盖。相同引用逐位置列出。
/// @post 只在端点接触的边不入列。反向来源在成品边右侧有材料。来源限本次各输入的规范边。
/// @complexity 除原始选面成本，按真实经过和展开的结果来源计量，来源排序按实际记录数收费。
/// @thread_safety 同步只读。取消、表示容量、预算或核验失败不返回部分材料或目录。
pub fn trace_region_coverage(inputs: &[RegionRef<'_>], rule: RegionCoverage) -> Result<RegionCoverageTrace> {
    trace_region_coverage_with_cancel(inputs, rule, CancellationToken::empty())
}

/// 可取消的批量覆盖追溯，材料、目录和精确切点共同交付。
pub fn trace_region_coverage_with_cancel(
    inputs: &[RegionRef<'_>], rule: RegionCoverage, cancel: CancellationToken<'_>,
) -> Result<RegionCoverageTrace> {
    trace_with_outer(inputs, rule, cancel, 0)
}

/// 统一的层数追溯准入。外层保留的驻留不含实际输入、区域借用及取消状态。
pub(crate) fn trace_with_outer(
    inputs: &[RegionRef<'_>], rule: RegionCoverage, cancel: CancellationToken<'_>, outer: u64,
) -> Result<RegionCoverageTrace> {
    let fixed = size_of::<(
        [&[RegionRef<'_>]; 4], [RegionCoverage; 3], [CancellationToken<'_>; 3],
        [Result<RegionCoverageTrace>; 2], [Result<PublishedRegionCoverageTrace>; 2], [usize; 4],
    )>();
    let fixed = crate::bridge::with_control(outer, fixed)?;
    trace_published_region_coverage(inputs.iter().copied().map(RegionRef::published), rule, cancel,
        size_of_val(inputs) as u64, fixed).map(RegionCoverageTrace)
}
