mod borrow;
mod geometry;

use crate::{CancellationToken, Result};
use cosmos_region_boundary_checker::nearest_algebraic_published_points;
use core::mem::size_of;

pub use cosmos_region_boundary_checker::{
    AlgebraicMetricDistanceNm, AlgebraicMetricExpression, AlgebraicMetricScalar,
    PublishedAlgebraicNearestPoints as AlgebraicNearestPoints,
};
pub use geometry::AlgebraicDistanceGeometry;

/// @brief 量测任意两份已发布闭几何，有序返回精确平方纳米距离和一组最近点。
/// @post 两侧非空时，左右点分别属于对应输入；接触和包含时两点为同一个实际公共点。
/// 点集按全部点量测。完整普通交或内缩的各维度一同参与，也可分别传入曲段或孤点。
/// Boundary 仅量测原边界支撑。两份闭环相互嵌套时，边界之间的距离仍可为正。
/// 任一侧为空时返回 `None`。
/// @note 并列时任选一组。结果不借用输入；整纳米阈值比较保留精确等号。
pub fn nearest_algebraic_points(
    left: AlgebraicDistanceGeometry<'_>, right: AlgebraicDistanceGeometry<'_>,
) -> Result<Option<AlgebraicNearestPoints>> {
    nearest_algebraic_points_with_cancel(left, right, CancellationToken::empty())
}

/// 可取消的代数闭几何量测。取消或失败不交付部分结果。
pub fn nearest_algebraic_points_with_cancel(
    left: AlgebraicDistanceGeometry<'_>, right: AlgebraicDistanceGeometry<'_>, cancel: CancellationToken<'_>,
) -> Result<Option<AlgebraicNearestPoints>> {
    nearest_with_outer_control(left, right, cancel, 0)
}

/// 量测语义与原入口相同，并把仍活的上层费用纳入准入。
pub(crate) fn nearest_with_outer_control(
    left: AlgebraicDistanceGeometry<'_>, right: AlgebraicDistanceGeometry<'_>,
    cancel: CancellationToken<'_>, outer: u64,
) -> Result<Option<AlgebraicNearestPoints>> {
    let control = size_of::<([AlgebraicDistanceGeometry<'_>; 4], [CancellationToken<'_>; 2],
        [Result<Option<AlgebraicNearestPoints>>; 2])>();
    nearest_algebraic_published_points([left.source(), right.source()], cancel, crate::bridge::with_control(outer, control)?)
}
