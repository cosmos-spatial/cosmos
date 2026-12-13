//! 两份闭材料的普通交，按维度分别持有解析几何。
use super::{AlgebraicOperands, AlgebraicRegion, CancellationToken, Result};
use super::region_inset::{ErosionCurves, ErosionPoints};
use crate::RegionIntersectionDimension;
use core::mem::size_of;
use cosmos_region_boundary_checker::{AlgebraicOperands as PublishedOperands, PublishedErosion};

/// 未被公共面积覆盖的解析接触曲段及闭端点。与普通内缩的曲段共享精确读取接口。
pub type AlgebraicContactCurves = ErosionCurves;
/// 公共面积和全部接触曲段之外的精确点，按横纵坐标字典序排列。
pub type AlgebraicIsolatedPoints = ErosionPoints;

/// 两侧普通交由三个自持部分组成。接触曲段可以在端点相接，端点也可落在面积边界。
pub struct AlgebraicOrdinaryIntersection {
    area: AlgebraicRegion,
    curves: AlgebraicContactCurves,
    points: AlgebraicIsolatedPoints,
}

impl AlgebraicOrdinaryIntersection {
    /// 共同开面的闭包，可用于同域下一次布尔。
    pub fn area(&self) -> &AlgebraicRegion { &self.area }
    /// 按共同排列细分的接触曲段。每段的开部在面积以外。
    pub fn contact_curves(&self) -> &AlgebraicContactCurves { &self.curves }
    /// 不在任何正维部分内的孤立点。
    pub fn isolated_points(&self) -> &AlgebraicIsolatedPoints { &self.points }

    /// 取出三个可独立使用和释放的所有者，不复制数值。
    pub fn into_parts(self) -> (AlgebraicRegion, AlgebraicContactCurves, AlgebraicIsolatedPoints) {
        (self.area, self.curves, self.points)
    }

    /// 返回交集中存在的最高维。若需查看更低维的接触，直接读取相应部分。
    pub fn dimension(&self) -> RegionIntersectionDimension {
        use RegionIntersectionDimension::{Area, Curve, Empty, Point};
        if !self.area.is_empty() { Area }
        else if !self.curves.is_empty() { Curve }
        else if !self.points.is_empty() { Point }
        else { Empty }
    }

    pub fn is_empty(&self) -> bool { self.dimension() == RegionIntersectionDimension::Empty }
}

impl AlgebraicRegion {
    /// 两份同坐标系闭区域的普通集合交，至少一侧是代数区域。
    /// 仅需二维正则面积时可使用 [Self::intersect]。
    pub fn intersect_ordinary<'a>(
        operands: impl Into<AlgebraicOperands<'a>>,
    ) -> Result<AlgebraicOrdinaryIntersection> {
        Self::intersect_ordinary_with_cancel(operands, CancellationToken::empty())
    }

    /// 同步借用两侧输入，以同一次精确排列取得面积、接触曲段和孤立点。
    /// 低维提取按实际原子、顶点、来源经过及输出位长计费。调用私有暂存，
    /// 所有部分一起交付，取消或资源不足时不返回任何部分。
    pub fn intersect_ordinary_with_cancel<'a>(
        operands: impl Into<AlgebraicOperands<'a>>, cancel: CancellationToken<'_>,
    ) -> Result<AlgebraicOrdinaryIntersection> {
        Self::intersect_ordinary_with_outer_control(operands.into(), cancel, 0)
    }

    /// 两入口共用一次排列和同一份分维发布。outer 保留调用者未移交的常驻及控制存储。
    /// 取消状态与两份输入按实际借用由内核接账，包括同体和共享外扩原料。
    pub(crate) fn intersect_ordinary_with_outer_control(
        operands: AlgebraicOperands<'_>, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<AlgebraicOrdinaryIntersection> {
        let control = size_of::<(
            [AlgebraicOperands<'_>; 4], [PublishedOperands<'_>; 4], [CancellationToken<'_>; 4],
            [Result<AlgebraicOrdinaryIntersection>; 4], [Result<PublishedErosion>; 3], [u64; 4],
        )>();
        let input = operands.published();
        let parts = cosmos_region_boundary_checker::intersect_ordinary_algebraic(
            input, cancel, crate::bridge::with_control(outer, control)?,
        )?;
        Ok(AlgebraicOrdinaryIntersection::from_published(parts))
    }
}

impl AlgebraicOrdinaryIntersection {
    pub(crate) fn from_published(parts: PublishedErosion) -> Self {
        Self {
            area: AlgebraicRegion(parts.area),
            curves: ErosionCurves(parts.curves),
            points: ErosionPoints(parts.points),
        }
    }
}
