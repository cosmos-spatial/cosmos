use super::{Execution, LineArc, PublishedRegion, WORKING_SET_LIMIT, frontier, invariant, is_clean_entry};
use crate::{error::{capacity_error, observe, rejected}, publication::PublishedRegionParts};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::MaterialMember::Inside;
use cosmos_runtime::ResourceLedger;
use cosmos_support_checker::PublishedSupport;
use core::mem::size_of;

#[cfg(test)]
mod tests;

/// @brief 以有限闭支撑裁断已发布区域，交付每个剩余连通开面的闭包。
/// @pre 输入同一精确坐标系，允许空区域、空支撑、解析弧、孔和多分量。
/// @post 两侧同面的桥及悬线不会分件。内部真面若不同，共缝在两个成品中方向相反。
/// @complexity 一次全局混合排列，按面归集 O(H+F) 个槽。局部严格规范化只处理各件
/// 实际分界，全部局部输入至多 H 条半边，局部候选照其实际相交计量。
/// @thread_safety 独占账目。全部成品共一份冻结目录，暂存归还后最终观察取消。
pub fn split_published_region(
    region: &PublishedRegion, wire: &PublishedSupport, cancel: CancellationToken<'_>, outer_control: u64,
) -> Result<PublishedRegionParts> {
    observe(cancel)?;
    let borrowed = region.borrowed_bytes()?.checked_add(wire.borrowed_bytes()?).ok_or_else(capacity_error)?;
    let ledger = ResourceLedger::new(borrowed, control_bytes(outer_control)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    run(region, wire, &ledger, cancel, || {})
}

fn control_bytes(outer: u64) -> Result<u64> {
    let local = size_of::<(
        [Execution<'_, '_>; 4], [&PublishedRegion; 4], [&PublishedSupport; 4],
        [Result<PublishedRegionParts>; 3], [Result<crate::publication::PreparedRegionParts<'_>>; 4],
        [CancellationToken<'_>; 6], [u64; 10], [usize; 12],
    )>() as u64;
    [
        frontier::control_bytes()?, super::wire_clip::input_control_bytes() as u64, outer, local,
    ].into_iter().try_fold(super::control::dimension_control_bytes()?, |sum, term| {
        sum.checked_add(term).ok_or_else(capacity_error)
    })
}

fn run(
    region: &PublishedRegion, wire: &PublishedSupport, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<PublishedRegionParts> {
    let entry = observe(cancel);
    if !is_clean_entry(ledger) { entry?; return Err(invariant()); }
    let execution = Execution { ledger, cancel, domain: LineArc };
    let result = entry.and_then(|()| execution.with_wire_material(wire, region, |_, checked, _, _| {
        let material = checked.material();
        execution.prepare_parts(&frontier::ArrangementFrontier(material.faces()), |face| {
            Ok(material.member(face).ok_or_else(rejected)? == Inside)
        })
    })).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel)
    });
    if result.is_err() { ledger.seal()?; }
    result
}
