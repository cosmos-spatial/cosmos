mod coordinate;
mod operands;
mod result;
mod squared_distance;
mod witness;
#[cfg(test)]
mod tests;

use super::{DistanceSource, PublishedNearestPoints, nearest_in, source};
use crate::{PublishedAlgebraicRegion, PublishedRegion, error::{capacity_error, observe, rejected}};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use core::mem::size_of;

pub use coordinate::OffsetNearestCoordinate;
pub use operands::OffsetDistanceOperands;
pub use result::{OffsetDistanceNm, PublishedOffsetNearestPoints};
pub use squared_distance::OffsetSquaredDistance;

fn total(radii: [u32; 2]) -> u64 { u64::from(radii[0]) + u64::from(radii[1]) }

/// @brief 求至少一侧为已发布外扩闭集的最短距离与有序点对。
/// @pre 每份代数侧都有受检闭圆盘外扩依据。普通侧可为点、线弧支撑或闭材料。
/// @post 两份最近源点及源平方距自持。接触和重叠返回同一真实公共点。
/// @complexity 复用两份源几何的普通距离。紧凑凸源另按已核顶点重建普通闭材料。
/// @thread_safety 只借用已发布输入。单次转接、根式结果和所有活跃借用贯通资源核算。
pub fn nearest_offset_published_points(
    inputs: OffsetDistanceOperands<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<Option<PublishedOffsetNearestPoints>> {
    nearest_offset(inputs, cancel, outer, false)
}

/// 上层已计入现有输入。扣除下游将在紧凑重借和源量测各阶段计入的真实借用，
/// 保留同一几何申请的共享规则，并按各阶段的原有账目移交实际取消状态。
pub fn nearest_offset_with_resident_control(
    inputs: OffsetDistanceOperands<'_>, cancel: CancellationToken<'_>, resident: u64,
) -> Result<Option<PublishedOffsetNearestPoints>> {
    nearest_offset(inputs, cancel, resident, true)
}

fn nearest_offset(
    inputs: OffsetDistanceOperands<'_>, cancel: CancellationToken<'_>, outer: u64, resident: bool,
) -> Result<Option<PublishedOffsetNearestPoints>> {
    observe(cancel)?;
    let (offsets, existing) = match inputs {
        OffsetDistanceOperands::OffsetLeft(a, b) => ([Some(a), None], [seed(a), Some(b)]),
        OffsetDistanceOperands::OffsetRight(a, b) => ([None, Some(b)], [Some(a), seed(b)]),
        OffsetDistanceOperands::Both(a, b) => ([Some(a), Some(b)], [seed(a), seed(b)]),
    };
    let [left, right] = offsets.map(|offset| offset.map_or(Ok(0), |value| {
        value.disk_offset_measurement_radius_nm().ok_or_else(|| Error::new(ErrorCode::ContractMismatch))
    }));
    let radii = [left?, right?];
    if offsets.into_iter().flatten().any(|value| value.piece_count() == 0)
        || existing.into_iter().flatten().any(DistanceSource::is_empty) {
        return Ok(None);
    }
    let same = matches!(offsets, [Some(a), Some(b)] if core::ptr::eq(a, b));
    let extra = extra_borrowed(offsets, same)?;
    let outer = if resident {
        let covered = source_bytes(existing)?.checked_add(extra).ok_or_else(capacity_error)?;
        outer.checked_sub(covered).ok_or_else(capacity_error)?
    } else {
        outer
    };
    let fixed = outer.checked_add(size_of::<(
        [OffsetDistanceOperands<'_>; 4], [Option<&PublishedAlgebraicRegion>; 4], [Option<DistanceSource<'_>>; 8],
        [DistanceSource<'_>; 6], [Option<PublishedRegion>; 4], [CancellationToken<'_>; 3],
        [Option<PublishedOffsetNearestPoints>; 3], [u64; 20],
    )>() as u64).ok_or_else(capacity_error)?;
    // 紧凑外扩的原料重借和源量测均另计一份取消状态。最终见证比较只计令牌控制，
    // 仍通过 fixed 保留真实状态及上层引用控制。
    let source_fixed = if resident {
        fixed.checked_sub(cancel.borrowed_state_bytes() as u64).ok_or_else(capacity_error)?
    } else {
        fixed
    };
    let first = make_seed(offsets[0], existing, source_fixed, extra, cancel)?;
    let a = existing[0].or(first.as_ref().map(DistanceSource::Region)).ok_or_else(rejected)?;
    let second = if same { None } else { make_seed(offsets[1], [Some(a), existing[1]], source_fixed, extra, cancel)? };
    let b = if same { a } else { existing[1].or(second.as_ref().map(DistanceSource::Region)).ok_or_else(rejected)? };
    let both = [a, b];
    let Some(original) = nearest_in(both, cancel, source_fixed, extra)? else { return Ok(None); };
    let borrowed = source::borrowed(both)?.checked_add(extra).ok_or_else(capacity_error)?;
    let witness = witness::choose(&original, radii, borrowed, fixed, cancel)?;
    drop((first, second));
    observe(cancel)?;
    Ok(Some(PublishedOffsetNearestPoints { original, radii, witness }))
}

fn source_bytes(active: [Option<DistanceSource<'_>>; 2]) -> Result<u64> {
    match active {
        [None, None] => Ok(0),
        [Some(a), None] | [None, Some(a)] => source::borrowed([a, a]),
        [Some(a), Some(b)] => source::borrowed([a, b]),
    }
}

fn seed(value: &PublishedAlgebraicRegion) -> Option<DistanceSource<'_>> {
    value.general_offset_seed().map(DistanceSource::Region)
}

fn extra_borrowed(offsets: [Option<&PublishedAlgebraicRegion>; 2], same: bool) -> Result<u64> {
    let mut extra = 0u64;
    for offset in offsets.into_iter().take(if same { 1 } else { 2 }).flatten() {
        // 一般外扩的内联句柄已经随对应的普通原料计入。边界页仍在本调用中活跃。
        let inline = offset.general_offset_seed().map_or(0, |_| size_of::<PublishedRegion>() as u64);
        let boundary = offset.boundary_borrowed_bytes()?.checked_sub(inline).ok_or_else(capacity_error)?;
        extra = extra.checked_add(boundary).ok_or_else(capacity_error)?;
    }
    Ok(extra)
}

fn make_seed(
    offset: Option<&PublishedAlgebraicRegion>, active: [Option<DistanceSource<'_>>; 2], fixed: u64, extra: u64,
    cancel: CancellationToken<'_>,
) -> Result<Option<PublishedRegion>> {
    let Some(offset) = offset else { return Ok(None); };
    if offset.general_offset_seed().is_some() { return Ok(None); }
    let borrowed = source_bytes(active)?;
    // 紧凑转接已登记自己的边界。此前签发的另一紧凑源和两份代数边界仍同时活跃。
    let extra = extra.checked_sub(offset.boundary_borrowed_bytes()?).ok_or_else(capacity_error)?;
    let outer = fixed.checked_add(extra).and_then(|n| n.checked_add(borrowed)).ok_or_else(capacity_error)?;
    offset.compact_offset_seed(cancel, outer).map(Some)
}
