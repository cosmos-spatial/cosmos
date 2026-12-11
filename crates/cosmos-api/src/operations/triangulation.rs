use crate::{CancellationToken, PointSet, Result};
pub use cosmos_triangulation_checker::{CdtInput, MeshDimension, TriangleConstraint, TriangleNeighbor, Triangulation,
    TriangulationCost, TriangulationEdge, TriangulationTriangle};
use core::mem::size_of;

/// 整纳米 P0 点集的精确无约束 Delaunay 网，保留共线链和凸包共线原站点。
pub fn delaunay(points: &PointSet) -> Result<Triangulation> {
    delaunay_with_cancel(points, CancellationToken::empty())
}

/// 可取消版本。返回区域网时所有有限三角形都是材料，凸包外为无界面。
pub fn delaunay_with_cancel(points: &PointSet, cancel: CancellationToken<'_>) -> Result<Triangulation> {
    let outer = size_of::<([&PointSet; 4], [CancellationToken<'_>; 4], [Result<Triangulation>; 4])>() as u64;
    cosmos_triangulation_checker::delaunay(points, cancel, outer)
}

/// 精确剖分一个简单线段外环及严格内孔。每个原顶点与原边原样保留，无 Steiner 点。
pub fn constrained_delaunay(input: CdtInput<'_>) -> Result<Triangulation> {
    constrained_delaunay_with_cancel(input, CancellationToken::empty())
}

/// 可取消的线段材料约束 Delaunay。有限面用 `material` 区分材料和孔或凸包内的外部。
pub fn constrained_delaunay_with_cancel(input: CdtInput<'_>, cancel: CancellationToken<'_>) -> Result<Triangulation> {
    let outer = size_of::<([CdtInput<'_>; 4], [CancellationToken<'_>; 4], [Result<Triangulation>; 4])>() as u64;
    cosmos_triangulation_checker::constrained_delaunay(input, cancel, outer)
}
