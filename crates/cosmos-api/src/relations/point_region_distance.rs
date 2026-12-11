use crate::{CancellationToken, Point, Region, Result};
use cosmos_region_boundary_checker::{distance_to_published_boundary, distance_to_published_region};
use core::mem::size_of;

pub use cosmos_region_boundary_checker::{
    NearestArc, NearestMaterial, PointRegionDistance, PointRegionDistanceCost, PointRegionDistances,
};

/// 单点最近几何的自持结果。可先释放原区域。
pub struct PointRegionDistanceResult(PointRegionDistances);

impl PointRegionDistanceResult {
    /// 借出完整精确平方距与最近几何视图。空区域对应空记录。
    pub fn get(&self) -> PointRegionDistance<'_> { self.0.get(0).expect("已核单点最近几何") }

    pub fn cost(&self) -> PointRegionDistanceCost { self.0.cost() }
}

impl Region {
    /// 计算整纳米点到闭材料的精确平方距离及全部最近材料。
    ///
    /// 材料内及边界返回零和查询点本身。空区域返回无最近材料。
    /// 外点返回孤立精确点及最大解析闭弧，保留全部并列。单位为 nm²。
    pub fn nearest_material(&self, point: Point) -> Result<PointRegionDistanceResult> {
        self.nearest_material_with_cancel(point, CancellationToken::empty())
    }

    /// 单点的可取消入口。失败或取消时没有部分结果。
    pub fn nearest_material_with_cancel(
        &self, point: Point, cancel: CancellationToken<'_>,
    ) -> Result<PointRegionDistanceResult> {
        distance_to_published_region(&self.0, core::slice::from_ref(&point), cancel, control())
            .map(PointRegionDistanceResult)
    }

    /// 按输入顺序计算最近材料。在同批复用定位、数值暂存和可用孔索引。
    /// 当无孔区域的批次包含外点时，用可核闭盒与严格距离界减少真实边求值。
    /// 重复坐标保留独立编号，全部输出独立持有。失败或取消时没有部分结果。
    pub fn nearest_material_batch(&self, points: &[Point]) -> Result<PointRegionDistances> {
        self.nearest_material_batch_with_cancel(points, CancellationToken::empty())
    }

    /// 批量入口的显式取消版本。定点截面不明确时回退到全部真实边。
    pub fn nearest_material_batch_with_cancel(
        &self, points: &[Point], cancel: CancellationToken<'_>,
    ) -> Result<PointRegionDistances> {
        distance_to_published_region(&self.0, points, cancel, control())
    }

    /// 求到全部真实已发布边界的精确平方距离及全部最近见证。
    ///
    /// 查询属于真边界时返回零及查询点本身；材料内部和孔内也参与正距离求值。
    /// 空区域对应空记录。非空结果可含孤立点、最大闭弧或整圆，单位为 nm²。
    pub fn nearest_boundary(&self, point: Point) -> Result<PointRegionDistanceResult> {
        self.nearest_boundary_with_cancel(point, CancellationToken::empty())
    }

    /// 单点边界查询的显式取消版本。成功结果自持，失败或取消时无部分结果。
    pub fn nearest_boundary_with_cancel(
        &self, point: Point, cancel: CancellationToken<'_>,
    ) -> Result<PointRegionDistanceResult> {
        distance_to_published_boundary(&self.0, core::slice::from_ref(&point), cancel, control())
            .map(PointRegionDistanceResult)
    }

    /// 按输入次序查询全部真实边界。重复坐标保留，批次复用精确暂存及可核闭盒树。
    pub fn nearest_boundary_batch(&self, points: &[Point]) -> Result<PointRegionDistances> {
        self.nearest_boundary_batch_with_cancel(points, CancellationToken::empty())
    }

    /// 批量边界查询的显式取消版本。孔、材料岛和外壳的真实边共同参与求值。
    pub fn nearest_boundary_batch_with_cancel(
        &self, points: &[Point], cancel: CancellationToken<'_>,
    ) -> Result<PointRegionDistances> {
        distance_to_published_boundary(&self.0, points, cancel, control())
    }
}

fn control() -> u64 {
    size_of::<([&Region; 4], [&[Point]; 4], [Point; 3], [CancellationToken<'_>; 5],
        [Result<PointRegionDistanceResult>; 3], [Result<PointRegionDistances>; 3])>() as u64
}
