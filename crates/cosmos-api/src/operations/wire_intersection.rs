use crate::{CancellationToken, Result, WireIntersectionDimension, WireIsolatedPoints, WireSet};
use cosmos_support_checker::{
    PublishedOrdinarySupportIntersection, intersection_dimension_published_supports_with_outer_control,
    ordinary_intersection_published_supports,
};
use core::mem::size_of;

/// 闭支撑参与普通交得到的全部几何。共同闭曲段与其覆盖以外的孤立点各自持有存储。
pub struct WireIntersection {
    curves: WireSet,
    points: WireIsolatedPoints,
}

impl WireIntersection {
    pub(crate) fn from_published((curves, points): PublishedOrdinarySupportIntersection) -> Self {
        Self { curves: WireSet(curves), points }
    }

    /// 共同非零闭曲段，可直接参加下一次一维运算。
    pub fn curves(&self) -> &WireSet { &self.curves }
    /// 按精确 `(x,y)` 字典序排列的孤立点。
    pub fn isolated_points(&self) -> &WireIsolatedPoints { &self.points }
    /// 分别取得共曲段和孤立点的所有者。无需复制几何。
    pub fn into_parts(self) -> (WireSet, WireIsolatedPoints) { (self.curves, self.points) }

    /// 以常量时间读取完整结果的最高维。
    pub fn dimension(&self) -> WireIntersectionDimension {
        use WireIntersectionDimension::{Curve, Empty, PointsOnly};
        if !self.curves.is_empty() { Curve }
        else if self.points.point_count() != 0 { PointsOnly }
        else { Empty }
    }

    pub fn is_empty(&self) -> bool { self.dimension() == WireIntersectionDimension::Empty }
}

impl WireSet {
    /// 求同坐标合同下两份闭支撑的普通交，保留闭曲段和孤立点。
    pub fn intersect_ordinary(&self, other: &Self) -> Result<WireIntersection> {
        self.intersect_ordinary_with_cancel(other, CancellationToken::empty())
    }

    /// 可取消的普通交。源支撑只投影一次，两个结果同账且以一次提交交付。
    pub fn intersect_ordinary_with_cancel(
        &self, other: &Self, cancel: CancellationToken<'_>,
    ) -> Result<WireIntersection> {
        let control = size_of::<(
            [[&Self; 2]; 2], [CancellationToken<'_>; 2], [Result<PublishedOrdinarySupportIntersection>; 2],
            [Result<WireIntersection>; 2], u64,
        )>() as u64;
        ordinary_intersection_published_supports(&self.0, &other.0, cancel, control)
            .map(WireIntersection::from_published)
    }

    /// 查询普通交最高维。沿异侧精确候选扫描取得结论。
    pub fn intersection_dimension(&self, other: &Self) -> Result<WireIntersectionDimension> {
        self.intersection_dimension_with_cancel(other, CancellationToken::empty())
    }

    /// 可取消的最高维查询，跳过共曲段和孤立点载荷的构造。
    pub fn intersection_dimension_with_cancel(
        &self, other: &Self, cancel: CancellationToken<'_>,
    ) -> Result<WireIntersectionDimension> {
        let control = size_of::<([[&Self; 2]; 2], [CancellationToken<'_>; 2], [Result<WireIntersectionDimension>; 2], u64)>() as u64;
        intersection_dimension_published_supports_with_outer_control(&self.0, &other.0, cancel, control)
    }
}
