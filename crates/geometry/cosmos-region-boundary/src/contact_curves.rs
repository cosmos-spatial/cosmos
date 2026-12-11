use crate::{RegionBoundaryGeometry, intersection::verify_pair, storage::{invariant_error, observe}};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{ArcDirection, FragmentIntersectionPoint, PrimitiveFragment};
use cosmos_support_checker::CheckedArrangementRegion;

/// @brief 派生两份单输入已检材料的普通交接触曲段候选。
/// @pre 两份凭据来自同一真实面对象，采用相同轮廓归属；材料已验明无开边重走且内部在左。
/// @post 每个两侧分别只有一份材料内部的原子开边访问一次，交付其闭片段的精确几何。
/// 线段沿字典序，圆弧沿逆时针；端点来自真实事件。
/// @return 绑定不合返回 `ContractMismatch`。取消或回调错误原传。候选须独立核验后发布。
/// @complexity C 为轮廓数，A 为原子边数。不计回调时，时间 O(C+A)，额外空间 O(1)。
/// @thread_safety 顺序访问不可变凭据与排列，回调在当前调用执行。
pub fn visit_contact_curve_candidates(
    a: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    b: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
    mut visit: impl FnMut(
        [FragmentIntersectionPoint<'_, '_, '_, '_, '_>; 2],
        RegionBoundaryGeometry<'_, '_, '_>,
    ) -> Result<()>,
) -> Result<()> {
    observe(cancel)?;
    let (a, b) = (a.material(), b.material());
    verify_pair(a, b, cancel)?;
    if a.input().is_none() || b.input().is_none() {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    let events = a.faces().components().rotation().events();
    for atom in 0..events.edge_count() {
        observe(cancel)?;
        let da = a.atom_delta(atom).ok_or_else(invariant_error)?;
        let db = b.atom_delta(atom).ok_or_else(invariant_error)?;
        // 材料差值已独立绑定来源。两个非零异号差值表示各占一侧，开边仍属于两个闭包。
        if matches!((da, db), (1, -1) | (-1, 1)) {
            let edge = events.edge(atom).ok_or_else(invariant_error)?;
            let [start, end] = edge.endpoints();
            let endpoints = [
                events.point(start).ok_or_else(invariant_error)?,
                events.point(end).ok_or_else(invariant_error)?,
            ];
            // 原子边给出真实开区间的参考方向，代表源只提供载体。
            let source = events.source_fragment(edge.carrier_source()).ok_or_else(invariant_error)?;
            let geometry = match source {
                PrimitiveFragment::Segment { line, .. } => RegionBoundaryGeometry::Segment(line),
                PrimitiveFragment::Arc { circle, .. } => RegionBoundaryGeometry::Arc {
                    circle,
                    direction: ArcDirection::Counterclockwise,
                },
            };
            visit(endpoints, geometry)?;
        }
    }
    observe(cancel)
}
