//! 已发布区域的真实有向边界来源。层数在开面上定义，正长来源在开原子上定义。
mod chain;
pub use chain::{
    PublishedMixedChainTrace, RegionChainSide, RegionChainSource, RegionChainSpan, RegionChainWrite,
    trace_published_mixed_chain,
};
mod encode;
mod mapping;
mod verify;
#[cfg(test)]
mod tests;

use super::{
    Arrangement, Coverage, Fragments, Group, Input, PublishedAlgebraicRegion, RegionCoverage,
    WORKING_SET_LIMIT, budget, cancel_at, capacity_error, check_rule, filled, observe_at, require, with_coverage,
};
use crate::algebraic::{
    AlgebraicBoundaryPieceView, general::{
        boolean::with_area, boundary_trace::{self as common, Pending, Storage, small}, buffer::Buffer,
        erosion, topology::{Boundary, Runs},
    },
};
use crate::error::{observe, rejected};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use mapping::Mapping;

/// 一次正长共段经过。输入位置和该输入的局部规范边号均从零起。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RegionCoverageSource {
    /// 原请求切片中的位置。重复引用占不同位置。
    pub input: u32,
    /// 普通区域的 edge 号或代数区域的 boundary_piece_view 号。
    pub edge: u32,
    /// 该输入的边界方向与成品方向相反，输入材料在成品有向段右侧。
    pub reversed: bool,
}

/// 沿规范片定向的正长子段。绝对层数取自两侧开面，不对边界上的点计层。
pub struct RegionCoverageSpan<'a> {
    pub geometry: AlgebraicBoundaryPieceView<'a>,
    pub left_depth: u32,
    pub right_depth: u32,
    labels: &'a [u32],
}

impl RegionCoverageSpan<'_> {
    pub fn source_count(&self) -> usize { self.labels.len() / 3 }

    /// O(1) 读取按原输入位置严格递增的来源，越界返回 None。
    pub fn source(&self, index: usize) -> Option<RegionCoverageSource> {
        let start = index.checked_mul(3)?;
        let &[input, edge, reverse] = self.labels.get(start..start.checked_add(3)?)? else { return None; };
        Some(RegionCoverageSource { input, edge, reversed: reverse != 0 })
    }
}

/// 自持的材料、逐段层数及可回查输入位置的成品边界。
pub struct PublishedRegionCoverageTrace(Storage);

impl PublishedRegionCoverageTrace {
    pub fn region(&self) -> &PublishedAlgebraicRegion { &self.0.region }
    pub fn into_region(self) -> PublishedAlgebraicRegion { self.0.region }
    /// 按实际区域、目录及必要切点依次登记。只借用至报告移交或释放，不向 C 交付地址。
    pub fn borrowed_allocation_ranges(&self) -> Result<[[usize; 2]; 8]> {
        self.0.borrowed_allocation_ranges()
    }

    pub fn span_count(&self, piece: usize) -> Option<usize> { self.0.span_count(piece) }

    pub fn span(&self, piece: usize, index: usize) -> Option<RegionCoverageSpan<'_>> {
        let (geometry, words) = self.0.span_data(piece, index)?;
        let [left, right, labels @ ..] = words else { return None; };
        Some(RegionCoverageSpan { geometry, left_depth: *left, right_depth: *right, labels })
    }
}

struct Context<'r, 'l> {
    groups: &'r [Group<'r>],
    mapping: &'r Mapping<'l>,
    cover: &'r Coverage<'l, 2>,
    a: &'r Arrangement<'l>,
    f: &'r Fragments<'l>,
    program: Option<chain::Program<'r, 'l>>,
}

/// @brief 与批量覆盖同一选面计算，额外交付按成品方向细分的层数和原边。
/// @pre 同 super::published_region_coverage。只接受可重放的稳定输入切片投影。
/// @post 同一位置在每个正长子段最多出现一次。相同引用的不同位置分别列出。
/// @complexity 除面积结果外，按经过与行数线性访问。N 个位置，P 次经过，S 份真实
/// 成品来源。另用 O(P log(N+1) + S log(S+1)) 比较，按真实位长和暂存量计费。
/// @thread_safety 同步只读。取消、容量、工作集和检查失败均无部分交付。
pub fn trace_published_region_coverage<'a>(
    inputs: impl ExactSizeIterator<Item = Input<'a>> + Clone, rule: RegionCoverage,
    cancel: CancellationToken<'_>, input_bytes: u64, outer: u64,
) -> Result<PublishedRegionCoverageTrace> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    check_rule(rule)?;
    let ledger = budget::budget(inputs.clone(), cancel, input_bytes, control(outer)?, WORKING_SET_LIMIT)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    execute(inputs, rule, cancel, &ledger, || {})
}

fn control(outer: u64) -> Result<u64> {
    let extra = size_of::<(
        [Mapping<'_>; 4], [Context<'_, '_>; 6], [Result<PublishedRegionCoverageTrace>; 4],
        [Buffer<'_, [u32; 4]>; 4], [BudgetedScratch<'_, [u32; 2]>; 4], [BudgetedScratch<'_, u32>; 6],
        [BudgetedScratch<'_, bool>; 6], [BudgetedScratch<'_, usize>; 6], [Result<Option<Pending<'_>>>; 4],
        [usize; 88], [u32; 48], [[i64; 2]; 6],
    )>() as u64;
    common::trace_control(outer)?.checked_add(extra).ok_or_else(capacity_error)
}

fn execute<'a>(
    inputs: impl ExactSizeIterator<Item = Input<'a>> + Clone, rule: RegionCoverage,
    cancel: CancellationToken<'_>, ledger: &ResourceLedger, before_commit: impl FnOnce(),
) -> Result<PublishedRegionCoverageTrace> {
    let pending = with_coverage(inputs, rule, cancel, ledger, true, |g, f, a, cover, directory| {
        prepare_trace(g, f, a, cover, directory.ok_or_else(rejected)?, None, ledger, cancel)
    });
    common::finish(pending, cancel, ledger, before_commit).map(PublishedRegionCoverageTrace)
}

fn prepare_trace<'a, 'l>(
    g: &mut crate::algebraic::general::geometry::Geometry<'l, '_>, f: &Fragments<'l>,
    a: &Arrangement<'l>, cover: &Coverage<'l, 2>, directory: super::Directory<'l, 'a>,
    program: Option<chain::Program<'_, 'l>>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<Pending<'l>>> {
    let (groups, roles) = directory;
    let mapping = Mapping::build(g, f, groups.as_slice(), roles.as_slice(), ledger)?;
    mapping.verify(g, f, a, groups.as_slice(), roles.as_slice())
        .map_err(cancel_at(ErrorStage::CandidateValidation))?;
    drop(roles);
    let context = Context { groups: groups.as_slice(), mapping: &mapping, cover, a, f, program };
    with_area(g, f, a, cover, ledger, |g, b, runs, region| {
        let (words, selected) = context.draft(b, runs, ledger, cancel)?;
        let index = common::freeze(words, ledger, cancel, |frozen| {
            context.verify(b, runs, frozen, selected.as_slice(), ledger, cancel)
        })?;
        let knots = erosion::prepare_points(g, a, selected.as_slice(), ledger)?;
        Ok(Pending { region, index, knots })
    })
}
