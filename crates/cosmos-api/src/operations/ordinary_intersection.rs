use crate::{CancellationToken, ContactCurves, IsolatedPoints, Region, RegionIntersectionDimension, Result};
use cosmos_region_boundary_checker::{
    PublishedOrdinaryIntersection, ordinary_intersection_published_regions_with_outer_control,
};
use core::mem::size_of;

/// 两份有界闭区域普通交的完整分维结果。
///
/// 面积部分、各闭曲段和各孤立点的并集即普通交。三部分自持，并可分别释放。
/// 曲段开部在面积部分之外，端点可与面积边界相接。孤立点在面积及所有曲段之外。
pub struct OrdinaryIntersection {
    area: Region,
    curves: ContactCurves,
    points: IsolatedPoints,
}

impl OrdinaryIntersection {
    /// 二维正则交，可用于下一次区域运算。
    pub fn area(&self) -> &Region { &self.area }
    /// 解析闭接触曲段。片段可能在真实排列事件处切分。
    pub fn contact_curves(&self) -> &ContactCurves { &self.curves }
    /// 按精确坐标字典序排列的孤立点。
    pub fn isolated_points(&self) -> &IsolatedPoints { &self.points }

    /// 按面积、曲段、孤立点的顺序取得三个所有者。常数时间，不复制载荷。
    pub fn into_parts(self) -> (Region, ContactCurves, IsolatedPoints) {
        (self.area, self.curves, self.points)
    }

    /// 常数时间读取完整结果中存在的最高维。
    pub fn dimension(&self) -> RegionIntersectionDimension {
        if !self.area.is_empty() {
            RegionIntersectionDimension::Area
        } else if self.curves.curve_count() != 0 {
            RegionIntersectionDimension::Curve
        } else if self.points.point_count() != 0 {
            RegionIntersectionDimension::Point
        } else {
            RegionIntersectionDimension::Empty
        }
    }

    /// 三个部分均为空时为真。
    pub fn is_empty(&self) -> bool { self.dimension() == RegionIntersectionDimension::Empty }
}

/// 求两份同坐标系闭区域的普通集合交，保留面积、接触曲段和孤立点。
///
/// 单次精确共同排列支持空区域、孔、解析圆弧、多分量及有理或二次端点。
/// 三部分分别经过独立核验，作为一个自持结果交付。只查询最高维时可使用
/// [`crate::intersection_dimension`]，只取二维区域时可使用 [`crate::intersect`]。
pub fn intersect_ordinary(a: &Region, b: &Region) -> Result<OrdinaryIntersection> {
    intersect_ordinary_with_cancel(a, b, CancellationToken::empty())
}

/// 可取消的普通集合交。取消、预算不足、容量不足或核验失败时不会交付任何部分。
///
/// 同步借用输入，调用独占暂存和账目。完成共同排列后按实际面及边界候选构造面积，
/// 按实际排列及写入规模提取和检查低维部分。最终取消观察发生在全部暂存释放之后。
pub fn intersect_ordinary_with_cancel(
    a: &Region, b: &Region, cancel: CancellationToken<'_>,
) -> Result<OrdinaryIntersection> {
    intersect_ordinary_with_outer_control(a, b, cancel, 0)
}

pub(crate) fn intersect_ordinary_with_outer_control(
    a: &Region, b: &Region, cancel: CancellationToken<'_>, outer: u64,
) -> Result<OrdinaryIntersection> {
    let control = size_of::<(
        [[&Region; 2]; 2], [CancellationToken<'_>; 2], [Result<PublishedOrdinaryIntersection>; 2],
        [Result<OrdinaryIntersection>; 2], u64,
    )>();
    ordinary_intersection_published_regions_with_outer_control(&a.0, &b.0, cancel, crate::bridge::with_control(outer, control)?)
        .map(|(area, curves, points)| OrdinaryIntersection { area: Region(area), curves, points })
}
