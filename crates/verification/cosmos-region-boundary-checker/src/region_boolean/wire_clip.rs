use super::{Execution, LineArc, WORKING_SET_LIMIT, control::dimension_control_bytes, invariant, is_clean_entry};
use crate::{PublishedRegion, error::{capacity_error, observe}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::ResourceLedger;
use cosmos_support_checker::{
    PreparedSupport, PreparedWireRegionIntersection, PublishedOrdinarySupportIntersection, PublishedSupport,
    prepare_wire_region_curves, prepare_wire_region_intersection, wire_region_output_control_bytes,
};
use core::mem::size_of;

mod input;
pub(super) use input::control_bytes as input_control_bytes;
#[cfg(test)]
mod tests;

/// @brief 按发布区域的闭材料裁剪已发布一维支撑。
/// @pre 两输入的纳米坐标系一致，调用期间只读。允许空集、孔、解析弧和精确二次端点。
/// @post outside 为假，保留支撑与闭材料的非零曲段。为真，保留材料外的开曲段的闭包。
/// 交包含共享边。差的切口端点仍在闭曲段上。结果自持并带本次派生来源。
/// @complexity 原始候选和真实面沿用通用线弧排列，只构造一次。后续访问实际原子边、
/// 出边星和材料成员。同载体接续和整圆锚点的规范化只处理所选子图。
/// @thread_safety 只借用输入，全部准备、检查与发布均由本次私有 16 GiB 账目计量。
pub fn clip_published_wire(
    wire: &PublishedSupport, region: &PublishedRegion, outside: bool,
    cancel: CancellationToken<'_>, outer_control: u64,
) -> Result<PublishedSupport> {
    observe(cancel)?;
    let ledger = ledger(wire, region, outer_control)?;
    run(&ledger, cancel, |execution| {
        execution.with_wire_material(wire, region, |embedding, material, split, bits| {
            prepare_wire_region_curves(embedding, material, split, bits[0], outside, &ledger, cancel)
        })
    }, |prepared| prepared.finish(cancel))
}

/// @brief 单次混合排列上的闭支撑与闭材料普通交，保留共曲段及其闭包之外的孤点。
/// @pre 两输入沿同一坐标合同，允许解析弧、孔和多分量。
/// @post 两个自持载荷同账，所有暂存归还后观察取消再一次移交。任一失败释放全部载荷。
/// @complexity 曲线部分同 clip_published_wire，点部分线性访问实际顶点、原子和来源。
/// @thread_safety 同步借用不可变输入，使用调用私有账目。
pub fn intersect_published_wire_region_ordinary(
    wire: &PublishedSupport, region: &PublishedRegion,
    cancel: CancellationToken<'_>, outer_control: u64,
) -> Result<PublishedOrdinarySupportIntersection> {
    observe(cancel)?;
    let ledger = ledger(wire, region, outer_control)?;
    run_ordinary(wire, region, &ledger, cancel, || {})
}

fn run_ordinary(
    wire: &PublishedSupport, region: &PublishedRegion, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<PublishedOrdinarySupportIntersection> {
    run(ledger, cancel, |execution| {
        execution.with_wire_material(wire, region, |embedding, material, split, bits| {
            prepare_wire_region_intersection(embedding, material, split, bits[0], ledger, cancel)
        })
    }, |prepared| {
        before_commit();
        prepared.finish(cancel)
    })
}

fn run<'l, P, T>(
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    prepare: impl FnOnce(Execution<'l, '_>) -> Result<P>,
    finish: impl FnOnce(P) -> Result<T>,
) -> Result<T> {
    let entry = observe(cancel);
    if !is_clean_entry(ledger) {
        entry?;
        return Err(invariant());
    }
    let result = entry.and_then(|()| prepare(Execution { ledger, cancel, domain: LineArc })).and_then(finish);
    if result.is_err() { ledger.seal()?; }
    result
}

fn control_bytes(outer_control: u64) -> Result<u64> {
    let local = size_of::<(
        [Execution<'_, '_>; 4], [&PublishedSupport; 5], [&PublishedRegion; 5],
        [Result<PreparedWireRegionIntersection<'_>>; 4], [Result<PreparedSupport<'_>>; 4],
        [Result<PublishedOrdinarySupportIntersection>; 3], [Result<PublishedSupport>; 3],
        [&ResourceLedger; 5], [CancellationToken<'_>; 6], [u64; 8],
    )>();
    [wire_region_output_control_bytes()?, outer_control, (local + input::control_bytes()) as u64]
        .into_iter().try_fold(dimension_control_bytes()?, |sum, value| sum.checked_add(value).ok_or_else(capacity_error))
}

fn borrowed_bytes(wire: &PublishedSupport, region: &PublishedRegion) -> Result<u64> {
    wire.borrowed_bytes()?.checked_add(region.borrowed_bytes()?).ok_or_else(capacity_error)
}

fn ledger(wire: &PublishedSupport, region: &PublishedRegion, outer_control: u64) -> Result<ResourceLedger> {
    ResourceLedger::new(borrowed_bytes(wire, region)?, control_bytes(outer_control)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)
}
