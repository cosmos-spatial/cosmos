//! 直接量测任意已发布解析闭材料和闭支撑。
mod arena;
mod borrowed;
pub use borrowed::bytes as algebraic_distance_borrowed_bytes;
mod candidate;
pub(super) mod disk;
mod feature;
mod location;
mod projection;
pub use projection::{AlgebraicProjectedInterval, AlgebraicProjectionGap, AlgebraicProjectedScalar,
    AlgebraicProjectionFrameView, PublishedAlgebraicProjection, project_published_algebraic_region};
pub use projection::operations as algebraic_projection_ops;
mod range;
mod result;
mod scalar;
pub mod scene;
mod search;
pub(super) mod stroke;
pub(super) mod stroke_check;
mod round;
mod round_angle;
pub(super) mod round_check;
mod source;
mod storage;
mod work;
#[cfg(test)]
mod tests;

use super::nearest::{Bounds, Tree, visit_pairs};
use arena::Arena;
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationState, CancellationToken, Result};
use cosmos_runtime::{PreparedResult, ResourceLedger};
use core::mem::size_of;
use feature::{Edge, Feature, Point};
use scalar::Scalar;
use search::{Pair, Search, Witness};

pub use result::{AlgebraicMetricDistanceNm, AlgebraicMetricExpression, AlgebraicMetricScalar,
    PublishedAlgebraicNearestPoints};
pub use source::AlgebraicDistanceSource;

/// @brief 量测二维材料、闭支撑、孤立点或普通交与内缩的分维并集的精确闭集合净距。
/// @pre 输入按各自已发布的合同保留真正边界及点。精确坐标单位为纳米。
/// @post 两侧非空时返回精确平方距和实际达到该值的有序点对，交叠时两点为同一公共点。
/// 两侧之一为空时返回 None。结果不借用输入。并列返回其中一组真实见证。
/// @complexity N、M 为两个输入的边和孤点数量，K 为实际 BVH 节点对或包含射线所访问节点数。
/// 建树 O(N log N+M log M)，筛选 O(K)，精确候选另按实际根式展开和有理位长计量。
/// 盒全部重叠或失去分离资格时，所访问的节点对或射线命中可达 O(NM)。
/// @thread_safety 输入只读，同次操作独有受账暂存。最终观察取消在移交前执行。
pub fn nearest_algebraic_published_points(
    inputs: [AlgebraicDistanceSource<'_>; 2], cancel: CancellationToken<'_>, outer: u64,
) -> Result<Option<PublishedAlgebraicNearestPoints>> {
    observe(cancel)?;
    let counts = [inputs[0].count()?, inputs[1].count()?];
    if counts.contains(&0) { return Ok(None); }
    let borrowed = borrowed::bytes(inputs)?;
    let entry = outer.checked_add(size_of::<borrowed::Spans>() as u64).ok_or_else(capacity_error)?;
    let fixed = fixed(entry)?;
    let limit = super::WORKING_SET_LIMIT;
    let ledger = ResourceLedger::new(borrowed, fixed, limit, limit)?;
    let output = prepare(inputs, counts, &ledger, cancel).and_then(|result| {
        observe(cancel)?;
        result.finish_for_return().map(PublishedAlgebraicNearestPoints).map_err(|(error, _)| error)
    });
    if output.is_err() { ledger.seal()?; }
    output.map(Some)
}

fn fixed(outer: u64) -> Result<u64> {
    // 与旧几何读取共用基础控制。额外覆盖根式算术原语两份有理固定槽、
    // 候选、双树前沿描述、搜索及包装阶段的同时活跃控制。
    super::controls()?.checked_add(outer)
        .and_then(|n| n.checked_add(local_control())).ok_or_else(capacity_error)
}

/// 自行按实际借用计入取消状态的查询只取其余固定控制，保留原元组的对齐余量。
fn arithmetic_control() -> u64 {
    local_control() - size_of::<CancellationState>() as u64
}

pub(super) fn local_control() -> u64 {
    size_of::<(
        CancellationState, [u32; 256], [cosmos_numeric::RationalRef<'_, '_>; 12],
        [Arena<'_, '_>; 4], [Search<'_, '_>; 2], [Tree<'_>; 4], [Pair; 6],
        [AlgebraicDistanceSource<'_>; 8], [Feature; 10], [Edge; 10], [Point; 28], [Scalar; 48],
        [usize; 160], [range::Range; 12], [i128; 16], [CancellationToken<'_>; 12], [Option<PreparedResult<'_, u32>>; 3],
    )>() as u64
}

fn prepare<'l>(
    inputs: [AlgebraicDistanceSource<'_>; 2], counts: [usize; 2],
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u32>> {
    let mut search = Search::new(ledger, cancel)?;
    let mut tree = |side: usize| {
        Tree::from_bounds(counts[side], ledger, cancel, |i| {
            search.reset();
            let w = &mut search.scratch;
            inputs[side].read(i, w)?.bounds(w).map(Bounds)
        })
    };
    let [a, b] = [tree(0)?, tree(1)?];
    let trees = [&a, &b];
    visit_pairs(trees, ledger, cancel, |ids, upper| {
        search.reset();
        search.witness = Witness::Features(ids);
        let src = &mut search.scratch;
        let left = inputs[0].read(ids[0], src)?;
        let right = inputs[1].read(ids[1], src)?;
        candidate::visit(&mut search, left, right)?;
        if let Some(bound) = search.upper() && upper.is_none_or(|prior| prior > bound) { *upper = Some(bound); }
        Ok(search.zero())
    })?;
    if !search.zero() { location::find(inputs, trees, &mut search)?; }
    search.verify(inputs)?;
    search.finish()
}
