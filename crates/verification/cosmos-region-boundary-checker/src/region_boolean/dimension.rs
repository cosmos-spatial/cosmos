use super::{
    Execution, LineArc, PublishedRegion, control::dimension_control_bytes,
    invariant, is_clean_entry, pair_ledger,
};
use crate::{error::{cancel_at, capacity_error, observe_at}, publication::disk};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorStage, Result};
use cosmos_region_boundary::{
    DiskContactKind, RegionIntersectionDimension, disk_contacts::classify_twice_radius,
    region_intersection_dimension,
};
use cosmos_runtime::{LedgerSnapshot, ResourceLedger};
use core::mem::size_of;

/// @brief 直接查询两份已发布闭区域的普通交最高维，返回空、点、曲线或面积。
/// @param a 第一份已发布区域，采用与 b 相同的坐标合同。
/// @param b 第二份已发布区域，允许借用同一对象。两输入均支持孔、多分量和空区域。
/// @param cancel 建立、核验和判读过程中持续观察，清理与封闭账目后进行最后一次观察。
/// @note 精确重借有理载体及有理或二次端点，保留解析弧向。共同排列和两份输入的
/// 材料经独立核验。对侧开扇区可共享点，共边两侧材料可以属于不同输入。
/// @return 结果按值返回，可脱离输入使用。预算、精确容量、检查失败及取消保留错误类别。
/// @complexity 共同排列及材料核验沿用线弧布尔运算的输入阶段。C、F、E、V 分别为
/// 轮廓、开面、细分子边和顶点数，维度判读时间 O(C+F+E+V)，额外空间 O(1)。
/// 两个规范双半圆盘按实际冻结记录识别与判定，时间和额外空间为 O(1)。
/// @thread_safety 只借不可变输入，使用本次调用独占的账目和暂存。
pub fn intersection_dimension_published_regions(
    a: &PublishedRegion,
    b: &PublishedRegion,
    cancel: CancellationToken<'_>,
) -> Result<RegionIntersectionDimension> {
    intersection_dimension_published_regions_with_outer_control(a, b, cancel, 0)
}

/// 库内适配入口，将上层固定控制计入本次维度查询账目。
pub fn intersection_dimension_published_regions_with_outer_control(
    a: &PublishedRegion,
    b: &PublishedRegion,
    cancel: CancellationToken<'_>,
    outer_control: u64,
) -> Result<RegionIntersectionDimension> {
    intersection_dimension(a, b, cancel, outer_control, false)
}

/// 上层账含仍活的取消状态，仅在双半圆盘识别阶段移交该状态的字节。
pub fn intersection_dimension_published_regions_with_resident_control(
    a: &PublishedRegion,
    b: &PublishedRegion,
    cancel: CancellationToken<'_>,
    outer_control: u64,
) -> Result<RegionIntersectionDimension> {
    intersection_dimension(a, b, cancel, outer_control, true)
}

fn intersection_dimension(
    a: &PublishedRegion,
    b: &PublishedRegion,
    cancel: CancellationToken<'_>,
    outer_control: u64,
    state_in_outer: bool,
) -> Result<RegionIntersectionDimension> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    if disk::possible(a) && disk::possible(b) {
        let disk_outer = if state_in_outer {
            outer_control.checked_sub(cancel.borrowed_state_bytes() as u64).ok_or_else(capacity_error)?
        } else {
            outer_control
        };
        let ledger = pair_ledger(a, b, disk_dimension_control(disk_outer)?)?;
        if let Some(dimension) = run_disk_dimension([a, b], &ledger, cancel, || {})? {
            return Ok(dimension);
        }
    }
    let exit = dimension_control_bytes()?.checked_add(outer_control).ok_or_else(capacity_error)?;
    let ledger = pair_ledger(a, b, exit)?;
    run_dimension([a, b], &ledger, cancel, || {})
}

fn disk_dimension_control(outer: u64) -> Result<u64> {
    let local = size_of::<(
        [[&PublishedRegion; 2]; 4], [Option<disk::Disk>; 4], [(i32, i32, u64); 4],
        [ResourceLedger; 2], [Result<ResourceLedger>; 2], [LedgerSnapshot; 2],
        [Result<Option<RegionIntersectionDimension>>; 3], [CancellationToken<'_>; 6], CancellationState,
    )>() as u64;
    disk::identification_control_bytes().checked_add(local)
        .and_then(|bytes| bytes.checked_add(outer)).ok_or_else(capacity_error)
}

fn run_disk_dimension(
    [a, b]: [&PublishedRegion; 2],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    after_cleanup: impl FnOnce(),
) -> Result<Option<RegionIntersectionDimension>> {
    let result = (|| {
        let input = cancel_at(ErrorStage::InputValidation);
        let Some(first) = disk::identify(a, cancel).map_err(input)? else { return Ok(None); };
        let Some(second) = disk::identify(b, cancel).map_err(input)? else { return Ok(None); };
        let dimension = match classify_twice_radius([first.terms(), second.terms()])? {
            None => RegionIntersectionDimension::Empty,
            Some(DiskContactKind::ExternalTangent) => RegionIntersectionDimension::Point,
            Some(_) => RegionIntersectionDimension::Area,
        };
        Ok(Some(dimension))
    })();
    // 认形已退账。只有实际命中的结果进入提交，未命中转向通用准入。
    ledger.seal()?;
    let dimension = result?;
    after_cleanup();
    let next = if dimension.is_some() { ErrorStage::Commit } else { ErrorStage::ResourceAdmission };
    observe_at(cancel, next)?;
    Ok(dimension)
}

#[cfg(test)]
mod tests;

pub(super) fn run_dimension(
    inputs: [&PublishedRegion; 2],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_return: impl FnOnce(),
) -> Result<RegionIntersectionDimension> {
    let entry = observe_at(cancel, ErrorStage::ResourceAdmission);
    if !is_clean_entry(ledger) {
        entry?;
        return Err(invariant());
    }
    let execute = Execution { ledger, cancel, domain: LineArc };
    let result = entry.and_then(|()| {
        execute.adapt(inputs, &|a, b| region_intersection_dimension(a, b, cancel))
    });
    // 枚举值独立于两份已检材料，暂存已经析构并实际退账。
    ledger.seal()?;
    let dimension = result?;
    before_return();
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(dimension)
}
