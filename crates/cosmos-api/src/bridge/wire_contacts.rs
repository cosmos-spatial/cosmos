//! 同步借用冻结线集和材料，桥接解析曲段和孤立点。
//! 外层已移交实际物理输入并集，取消状态仍在外层。下层按原合同重计两者。
//! 沿用一次共同排列，成本随候选、事件、输出及精确位长增长。失败不移交部分几何。

use crate::{
    AlgebraicRegion, AlgebraicWireIntersection, CancellationToken, ErosionCurves, Error, ErrorCode,
    RegionRef, Result, WireSet,
    operations::wire_algebraic::{boundary_control, from_contacts, outer as clip_control},
};
use cosmos_region_boundary_checker::{
    clip_wire_algebraic, intersect_published_boundaries, intersect_wire_algebraic_ordinary,
    intersect_wire_published_boundary,
};

fn control(outer: u64, cancel: CancellationToken<'_>, facade: u64) -> Result<u64> {
    super::with_state_covered(outer, cancel)?.checked_add(facade)
        .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))
}

/// 取被闭材料覆盖的正长曲段，outside 为真时取外部开段闭包。保留解析切口。
pub fn clip_algebraic(
    wire: &WireSet, region: &AlgebraicRegion, outside: bool, outer: u64, cancel: CancellationToken<'_>,
) -> Result<ErosionCurves> {
    let fixed = control(outer, cancel, clip_control())?;
    clip_wire_algebraic(&wire.0, &region.0, outside, cancel, fixed).map(ErosionCurves)
}

/// 交付线面普通交，孤立切点只在不被公共曲段覆盖时出现。
pub fn intersect_wire_algebraic_all(
    wire: &WireSet, region: &AlgebraicRegion, outer: u64, cancel: CancellationToken<'_>,
) -> Result<AlgebraicWireIntersection> {
    let fixed = control(outer, cancel, clip_control())?;
    intersect_wire_algebraic_ordinary(&wire.0, &region.0, cancel, fixed).map(from_contacts)
}

/// 线集只与真边界求交，不保留材料内部开段。
pub fn intersect_wire_boundary(
    wire: &WireSet, region: RegionRef<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<AlgebraicWireIntersection> {
    let fixed = control(outer, cancel, boundary_control())?;
    intersect_wire_published_boundary(&wire.0, region.published(), cancel, fixed).map(from_contacts)
}

/// 两区域真边界的公共部分，包括整段重合和孤立点。允许同体。
pub fn intersect_boundaries(
    left: RegionRef<'_>, right: RegionRef<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<AlgebraicWireIntersection> {
    let fixed = control(outer, cancel, boundary_control())?;
    intersect_published_boundaries([left.published(), right.published()], cancel, fixed).map(from_contacts)
}
