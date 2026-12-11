use super::{Execution, LineArc, control::dimension_control_bytes, invariant, is_clean_entry, pair_ledger};
use crate::{
    PublishedContactCurves, PublishedRegion,
    error::{capacity_error, observe},
    publication::{PreparedContactCurves, contact_curve_publication_control_bytes, prepare_contact_curves},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::ResourceLedger;
use core::mem::size_of;

/// @brief 提取两份发布区域普通交中未被二维正则交覆盖的开曲段，并补齐各段端点。
/// @pre 两份已发布的有界正则闭区域采用同一坐标合同，支持空区域、孔和多个材料分量。
/// @post 结果自持，可包含线段及解析圆弧。真实事件可以切分曲段，端点可以位于二维交边界。
/// 有理或实二次端点、载体和方向在输入释放后仍可借给普通闭片段求交入口。
/// @return 没有非零曲段时返回空报告。容量、预算、取消及独立检查失败保持各自错误。
/// @complexity 共同排列与真实材料核验沿用线弧布尔运算。C 为轮廓数、A 为原子边数、
/// E 为细分子边数、L 为冻结载荷字数。提取及检查耗时 O(C+A+E+L)，
/// 额外动态空间为 O(L) 载荷字和一个固定共享控制块。
/// @thread_safety 只借用不可变输入，调用独占账目和暂存。最后一次取消观察在全部暂存释放后。
pub fn contact_curves_published_regions(
    a: &PublishedRegion,
    b: &PublishedRegion,
    cancel: CancellationToken<'_>,
) -> Result<PublishedContactCurves> {
    observe(cancel)?;
    let ledger = pair_ledger(a, b, contact_curve_control_bytes()?)?;
    run_contact_curves([a, b], &ledger, cancel, |_| {}, || {})
}

pub(super) fn contact_curve_control_bytes() -> Result<u64> {
    let output = 6 * size_of::<Result<PreparedContactCurves<'_>>>()
        + 3 * size_of::<Result<PublishedContactCurves>>()
        + size_of::<(&Execution<'_, '_>, fn(&mut [u32]), &ResourceLedger, [CancellationToken<'_>; 3])>();
    dimension_control_bytes()?.checked_add(contact_curve_publication_control_bytes()?)
        .and_then(|bytes| bytes.checked_add(output as u64)).ok_or_else(capacity_error)
}

pub(super) fn run_contact_curves(
    inputs: [&PublishedRegion; 2],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_freeze: fn(&mut [u32]),
    before_commit: impl FnOnce(),
) -> Result<PublishedContactCurves> {
    let entry = observe(cancel);
    if !is_clean_entry(ledger) {
        entry?;
        return Err(invariant());
    }
    let execute = Execution { ledger, cancel, domain: LineArc };
    let result = entry.and_then(|()| {
        execute.adapt(inputs, &|a, b| prepare_contact_curves([a, b], ledger, cancel, before_freeze))
    }).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel)
    });
    if result.is_err() {
        ledger.seal()?;
    }
    result
}
