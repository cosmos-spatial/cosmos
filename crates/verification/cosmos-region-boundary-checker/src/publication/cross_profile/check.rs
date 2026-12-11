//! 成品检查按冻结的规范边反解投影，再证明每个开区间的材料边组成。

#[path = "directory.rs"]
mod directory;
#[path = "pieces.rs"]
mod pieces;
#[path = "coverage.rs"]
mod coverage;
#[path = "source_proof.rs"]
mod source_proof;

use super::slots;
use crate::{PublishedRegion, error::{capacity_error, observe, require}, publication::payload::Payload};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::cross_profile::{BoundaryEdge, Projection};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 从冻结目录核对规范点、边、闭游走和分量，再核对材料投影的完整覆盖。
/// @pre 两份未检投影以本次发布输入的稳定编号解释。候选几何逐边与冻结记录和原载体绑定。
/// @post 只有冻结记录与全部材料区间吻合才返回成功。无交界分量同样参加扫描。
/// @complexity E 个成品边、N 个源游走与 B 个实际检查区间。时间
/// O(E log(E+1)+(N+B) log(N+1))，暂存 O(N+E)。
pub(super) fn verify(
    inputs: [&PublishedRegion; 2], projections: [Projection<'_>; 2], geometry: &[BoundaryEdge],
    data: &Payload<'_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    let [a, b] = projections;
    let a = source_proof::verify(inputs[0], 0, a, ledger, cancel)?;
    let b = source_proof::verify(inputs[1], 1, b, ledger, cancel)?;
    directory::verify(inputs, geometry, data, ledger, cancel)?;
    let count = geometry.len().checked_mul(3).ok_or_else(capacity_error)?;
    let mut pieces = BudgetedScratch::try_allocate(ledger, count)?;
    for (id, &source) in geometry.iter().enumerate() {
        observe(cancel)?;
        let edge = data.edge(id)?;
        require(self::pieces::visit(source, [edge.left_component, edge.right_component], |p| pieces.push(p))?)?;
    }
    cosmos_intersection::try_sort(pieces.as_mut_slice(), |a, b| {
        observe(cancel)?;
        Ok((a.lane, a.range[0]).cmp(&(b.lane, b.range[0])))
    })?;
    let mut marks = slots(ledger, data.shape.components, cancel)?;
    let mut verifier = coverage::Verifier::new(pieces.as_slice(), data, marks.as_mut_slice());
    // 不借候选的配对归并。对每个 A 独立确定 B 的首个可能区间，然后核完该连续候选段。
    for left in a.shells() {
        observe(cancel)?;
        let first = b.shells().partition_point(|row| row.range[1] <= left.range[0]);
        for right in &b.shells()[first..] {
            observe(cancel)?;
            if right.range[0] >= left.range[1] { break; }
            require(left.axis == right.axis)?;
            let range = [left.range[0].max(right.range[0]), left.range[1].min(right.range[1])];
            verifier.check_pair(range, [*left, *right], [a.holes(), b.holes()], cancel)?;
        }
    }
    verifier.finish(cancel)?;
    observe(cancel)
}

pub(super) fn control_bytes() -> u64 {
    use core::mem::size_of;
    use cosmos_region_boundary::cross_profile::{Curve, Vertex};
    size_of::<(
        [coverage::Verifier<'_>; 3],
        [pieces::Piece; 18], [Option<pieces::Piece>; 16], [Curve; 20], [Vertex; 16],
        [BudgetedScratch<'_, pieces::Piece>; 4], [BudgetedScratch<'_, u8>; 8],
        [crate::PublishedRegionEdge<'_>; 8], [crate::PublishedRegionWalk<'_>; 6],
        [crate::PublishedRegionComponent<'_>; 6], [crate::RegionPoint<'_>; 8], [crate::RegionRational<'_>; 12],
        [cosmos_region_boundary::window_clip::ClipRational; 90], [usize; 64], [Result<()>; 8],
    )>() as u64 + source_proof::control_bytes()
}
