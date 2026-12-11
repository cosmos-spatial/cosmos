use super::{Execution, LineArc, WORKING_SET_LIMIT, control::contour_adapter_control_bytes, invariant, is_clean_entry};
use crate::{PublishedRegion, error::{capacity_error, observe}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ContourInput;
use cosmos_runtime::ResourceLedger;
use cosmos_support_checker::{PreparedSupport, PublishedSupport, contour_support_control_bytes, prepare_contour_support};
use core::mem::size_of;

/// @brief 从发布区域的每条有向闭游走提取完整拓扑边界的一维闭支撑。
/// @param input 已检查并发布的有界正则闭区域，允许空区域、孔和多个分量。
/// @param cancel 同步调用的取消信号，空 token 表示恒不取消。
/// @return 自持规范支撑。精确容量、预算、分配、来源拒绝和取消保持各自错误类别。
/// @post 各游走的原始出现、首尾邻接和方向均可追溯至本次输入的稳定游走号和边位置。
/// 共享接点只有一个规范点。区域退还后，解析线弧和精确端点仍可供一维运算借用。
/// @complexity N 为发布边数，W 为游走数，L 为最大有理分量位长。P 为稳定点数。投影需
/// O((P+N)L³+W) 时间、O(P+N+W) 定容槽及 O(L) 位暂存。来源以同一不可变切片绑定。闭盒、事件、规范化和冻结检查
/// 关于实际候选对数与输出规模的复杂度沿用 [`cosmos_support_checker::publish_raw_support`]。
/// @note 从已检分界完备性取得几何覆盖。按真实载体、方向及有理或二次坐标重借，无量化。
/// @thread_safety 输入允许并发只读。调用独占一份 16 GiB 账目，暂存归还后观察取消再移交。
pub fn boundary_support_published_region(
    input: &PublishedRegion,
    cancel: CancellationToken<'_>,
) -> Result<PublishedSupport> {
    boundary_support_published_region_with_outer_control(input, cancel, 0)
}

/// 计入 SDK 返回控制，沿用完整边界提取的精确输入与自持结果合同。
pub fn boundary_support_published_region_with_outer_control(
    input: &PublishedRegion,
    cancel: CancellationToken<'_>,
    outer_control: u64,
) -> Result<PublishedSupport> {
    observe(cancel)?;
    let fixed = control_bytes()?.checked_add(outer_control).ok_or_else(capacity_error)?;
    let ledger = ResourceLedger::new(input.borrowed_bytes()?, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    run(input, &ledger, cancel, || {})
}

fn control_bytes() -> Result<u64> {
    // 支撑入口已计一份账目控制、取消状态、底层数值叶和共享块的操作控制。
    let entry = size_of::<(
        Execution<'_, '_>, [&PublishedRegion; 4], [&ResourceLedger; 3],
        [CancellationToken<'_>; 3], &[ContourInput<'_, '_, '_>],
        [Result<PreparedSupport<'_>>; 2], [Result<PublishedSupport>; 2],
        [Result<u64>; 3], Result<()>,
    )>();
    let local = u64::try_from(entry + contour_adapter_control_bytes()).map_err(|_| capacity_error())?;
    contour_support_control_bytes()?.checked_add(local).ok_or_else(capacity_error)
}

fn run(
    input: &PublishedRegion,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<PublishedSupport> {
    let entry = observe(cancel);
    if !is_clean_entry(ledger) {
        entry?;
        return Err(invariant());
    }
    let execute = Execution { ledger, cancel, domain: LineArc };
    let result = entry.and_then(|()| {
        execute.with_contours([input], |source| {
            prepare_contour_support(source.contours(), source.edge_count(), source.component_bits(), ledger, cancel, |original| {
                source.verify([input], original, cancel)
            })
        })
    }).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel)
    });
    if result.is_err() {
        ledger.seal()?;
    }
    result
}

#[cfg(test)]
mod tests;
