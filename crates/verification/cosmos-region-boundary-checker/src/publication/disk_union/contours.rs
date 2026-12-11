use super::{geometry::DiskGeometry, source, super::PreparedRegion};
use crate::{Disk, error::{capacity_error, observe, observe_at, rejected, require}, region_boolean::prepare_accounted_filled_contours};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_intersection::{ContourClosure, ContourInput, FillRule, PrimitiveFragment, ReborrowedFragment, ReborrowedFragmentView};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::size_of;

/// @brief 以原盘的正向双半圆形成一次完整填充。覆盖任意相切、重复和多盘分量。
/// @pre `count` 是原输入中正直径圆数。所有适配对象与结果同账。
/// @post 开面上绕数等于真实覆盖盘数，非零面闭包恰为并集。
/// @complexity 构造适配 O(N) 时间和空间。后续沿精确排列、填充与独立签发的实际成本。
pub(super) fn prepare<'l>(
    input: &[Disk], count: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedRegion<'l>> {
    prepare_with(input, count, ledger, cancel, core::convert::identity)
}

pub(super) fn prepare_with<'l>(
    input: &[Disk], count: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    mut adjust_proposal: impl FnMut(Disk) -> Disk,
) -> Result<PreparedRegion<'l>> {
    let mut disks = BudgetedScratch::try_allocate(ledger, count)?;
    for &disk in input {
        observe(cancel)?;
        if disk.diameter_nm != 0 {
            disks.push(DiskGeometry::new(adjust_proposal(disk)))?;
        }
    }
    require(disks.as_slice().len() == count)?;
    let mut inputs = BudgetedScratch::try_allocate(ledger, count)?;
    let mut views = BudgetedScratch::try_allocate(ledger, count)?;
    // 原盘的规范载体分量至多 64 位，端点至多 33 位。四个互素检查槽各三字。
    let mut workspace = [0u32; 12];
    let mut widths = [1, 1];
    for disk in disks.as_slice() {
        observe(cancel)?;
        let halves = [disk.half(0).reborrow(&mut workspace, cancel)?, disk.half(1).reborrow(&mut workspace, cancel)?];
        let (h, e) = halves[0].component_bits();
        widths = [widths[0].max(h), widths[1].max(e)];
        inputs.push(halves)?;
    }
    for [a, b] in inputs.as_slice() {
        views.push([a.view(&mut workspace, cancel)?, b.view(&mut workspace, cancel)?])?;
    }
    let mut fragments = BudgetedScratch::try_allocate(ledger, count)?;
    for [a, b] in views.as_slice() {
        observe(cancel)?;
        fragments.push([a.fragment(), b.fragment()])?;
    }
    let mut ready = fragments.as_slice().iter();
    for &disk in input {
        observe_at(cancel, ErrorStage::CandidateValidation)?;
        if disk.diameter_nm != 0 {
            source::contour(*ready.next().ok_or_else(rejected)?, disk)?;
        }
    }
    require(ready.next().is_none())?;
    let mut contours = BudgetedScratch::try_allocate(ledger, count)?;
    for pair in fragments.as_slice() {
        observe(cancel)?;
        contours.push(ContourInput { fragments: pair, closure: ContourClosure::Closed })?;
    }
    let spans = count.checked_mul(2).ok_or_else(capacity_error)?;
    prepare_accounted_filled_contours(contours.as_slice(), spans, widths, FillRule::NonZero, ledger, cancel)
}

pub(super) fn control_bytes() -> u64 {
    size_of::<([BudgetedScratch<'_, u32>; 12], [DiskGeometry; 4], [ReborrowedFragment<'_>; 8],
        [ReborrowedFragmentView<'_, '_>; 8], [PrimitiveFragment<'_, '_, '_>; 4],
        [ContourInput<'_, '_, '_>; 4], [u32; 12], [usize; 12])>() as u64
}
