//! 有理载体线网与代数闭材料的精确跨维运算。
use crate::{
    AlgebraicContactCurves, AlgebraicIsolatedPoints, AlgebraicRegion, CancellationToken, ErosionCurves,
    ErosionPoints, Result, WireIntersectionDimension, WireSet,
};
use core::mem::size_of;
use cosmos_region_boundary_checker::{
    PublishedErosion, PublishedErosionCurves, clip_wire_algebraic, intersect_wire_algebraic_ordinary,
};

/// 线面普通交或边界求交的自持解析曲段和未被其覆盖的孤点。可独立于输入读取。
pub struct AlgebraicWireIntersection {
    curves:AlgebraicContactCurves,
    points:AlgebraicIsolatedPoints,
}

impl AlgebraicWireIntersection {
    pub fn curves(&self) -> &AlgebraicContactCurves { &self.curves }
    pub fn isolated_points(&self) -> &AlgebraicIsolatedPoints { &self.points }
    pub fn into_parts(self) -> (AlgebraicContactCurves,AlgebraicIsolatedPoints) {
        (self.curves,self.points)
    }

    /// 以最高非空维度区分曲段、仅有点以及空集。
    pub fn dimension(&self) -> WireIntersectionDimension {
        use WireIntersectionDimension::{Curve,Empty,PointsOnly};
        if !self.curves.is_empty() { Curve } else if !self.points.is_empty() { PointsOnly } else { Empty }
    }
    pub fn is_empty(&self) -> bool { self.dimension()==WireIntersectionDimension::Empty }
}

impl WireSet {
    /// 在代数闭材料内保留非零曲段及其端点，含边界共段。纯点接触不进入一维正则交。
    pub fn intersect_algebraic_region(&self, region:&AlgebraicRegion) -> Result<AlgebraicContactCurves> {
        self.intersect_algebraic_region_with_cancel(region,CancellationToken::empty())
    }

    /// 可取消的正则交。保留解析切口，辅助分段不改变一维集合。
    pub fn intersect_algebraic_region_with_cancel(
        &self, region:&AlgebraicRegion, cancel:CancellationToken<'_>,
    ) -> Result<AlgebraicContactCurves> {
        clip_wire_algebraic(&self.0,&region.0,false,cancel,outer()).map(ErosionCurves)
    }

    /// 取代数闭材料外的开曲段闭包。扣掉边界共段，保留切口端点。
    pub fn difference_algebraic_region(&self, region:&AlgebraicRegion) -> Result<AlgebraicContactCurves> {
        self.difference_algebraic_region_with_cancel(region,CancellationToken::empty())
    }

    /// 可取消的正则差。单个相切点不从剩余支撑中挖去。
    pub fn difference_algebraic_region_with_cancel(
        &self, region:&AlgebraicRegion, cancel:CancellationToken<'_>,
    ) -> Result<AlgebraicContactCurves> {
        clip_wire_algebraic(&self.0,&region.0,true,cancel,outer()).map(ErosionCurves)
    }

    /// @brief 与代数闭材料作普通交，同时交付曲段和未覆盖的孤点。
    /// @pre 线网和材料采用同一精确坐标系。空值合法。
    /// @post 保留精确交点，线段按端点序，圆弧按逆时针。曲段数不代表连通数。
    /// @complexity 一次共同排列，按实际候选、事件、骨架探测和位长计费。
    /// @thread_safety 只读输入，成功返回自持结果。取消或失败不部分交付。
    pub fn intersect_algebraic_region_ordinary(
        &self, region:&AlgebraicRegion,
    ) -> Result<AlgebraicWireIntersection> {
        self.intersect_algebraic_region_ordinary_with_cancel(region,CancellationToken::empty())
    }

    /// 可取消普通交。两部分移交前统一观察取消。
    pub fn intersect_algebraic_region_ordinary_with_cancel(
        &self, region:&AlgebraicRegion, cancel:CancellationToken<'_>,
    ) -> Result<AlgebraicWireIntersection> {
        let parts = intersect_wire_algebraic_ordinary(&self.0,&region.0,cancel,outer())?;
        Ok(from_contacts(parts))
    }
}

pub(crate) fn outer() -> u64 {
    size_of::<(
        [&WireSet;4], [&AlgebraicRegion;4], [CancellationToken<'_>;4],
        [Result<AlgebraicWireIntersection>;3], [Result<PublishedErosion>;2],
        [Result<AlgebraicContactCurves>;3], [Result<PublishedErosionCurves>;2], u64,
    )>() as u64
}

use crate::RegionRef;
use cosmos_region_boundary_checker::{
    PublishedRegionRef, intersect_published_boundaries, intersect_wire_published_boundary,
};

/// @brief 两份普通或代数区域的真实边界求交，包含外框、孔壁和岛边。
/// @pre 两侧位于同一坐标系，可传入相同或空的区域。
/// @post 共同非零曲段保持解析几何。穿越、相切等公共点只在未被曲段覆盖时单列。
/// @complexity 一次共同排列，按实际单调片、闭盒相遇、真实事件与精确位长计费。
/// @thread_safety 只读输入，返回自持曲段和点。预算或核验失败无部分交付。
pub fn intersect_region_boundaries<'a>(
    left: impl Into<RegionRef<'a>>, right: impl Into<RegionRef<'a>>,
) -> Result<AlgebraicWireIntersection> {
    intersect_region_boundaries_with_cancel(left, right, CancellationToken::empty())
}

/// 可取消版。先观察取消，空侧返回空交集。
pub fn intersect_region_boundaries_with_cancel<'a>(
    left: impl Into<RegionRef<'a>>, right: impl Into<RegionRef<'a>>, cancel: CancellationToken<'_>,
) -> Result<AlgebraicWireIntersection> {
    let inputs = [left.into().published(), right.into().published()];
    intersect_published_boundaries(inputs, cancel, boundary_control()).map(from_contacts)
}

impl WireSet {
    /// @brief 只取线集与区域真实边界的共同曲段、穿越点和切点。
    /// @post 不收入位于材料内部的开段。结果自持，空输入合法。
    /// @complexity 一次共同排列，另按原子、顶点、经过和实际输出线性处理。
    /// @thread_safety 同步只读，失败时不交付部分结果。
    pub fn intersect_region_boundary<'a>(
        &self, region: impl Into<RegionRef<'a>>,
    ) -> Result<AlgebraicWireIntersection> {
        self.intersect_region_boundary_with_cancel(region, CancellationToken::empty())
    }

    /// 可取消版。点和曲段在移交前统一观察取消。
    pub fn intersect_region_boundary_with_cancel<'a>(
        &self, region: impl Into<RegionRef<'a>>, cancel: CancellationToken<'_>,
    ) -> Result<AlgebraicWireIntersection> {
        intersect_wire_published_boundary(&self.0, region.into().published(), cancel, boundary_control())
            .map(from_contacts)
    }
}

pub(crate) fn from_contacts(parts: PublishedErosion) -> AlgebraicWireIntersection {
    AlgebraicWireIntersection { curves: ErosionCurves(parts.curves), points: ErosionPoints(parts.points) }
}

pub(crate) fn boundary_control() -> u64 {
    size_of::<(
        [RegionRef<'_>; 8], [PublishedRegionRef<'_>; 6], [&WireSet; 4], [CancellationToken<'_>; 4],
        [Result<AlgebraicWireIntersection>; 4], [Result<PublishedErosion>; 4], u64,
    )>() as u64
}
