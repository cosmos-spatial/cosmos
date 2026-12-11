use super::{
    Execution, Intersection, LineArc, PublishedRegion, control::dimension_control_bytes,
    invariant, is_clean_entry, pair_ledger,
};
use crate::{
    error::{capacity_error, observe},
    publication::{
        PreparedOrdinaryIntersection, PublishedOrdinaryIntersection, contact_curve_publication_control_bytes,
        isolated_publication_control_bytes, prepare_contact_curves, prepare_isolated_contacts,
    },
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{ResourceLedger, three_shared_results_control_cost};
use core::mem::size_of;

/// @brief 从一份精确共同排列取得两份有界闭区域普通交的全部维度。
/// @pre 两输入使用相同坐标合同，允许精确有理或实二次端点，支持解析弧、孔和多分量。
/// @post 二维材料、闭接触曲段及孤立点合起来覆盖普通交。曲段开部不在二维闭包内，
/// 端点可以与面积相接。孤立点既不属于该闭包，也不属于任何接触曲段。
/// @return 各分量自持且可独立释放。取消、容量、资源或独立核验失败时全体候选回收。
/// @complexity 共同排列和二维输出沿用通用线弧布尔路径。C、A、E、V 为轮廓、
/// 原子边、细分子边和顶点数，L 为低维载荷字数。额外提取及核验时间
/// O(C+A+E+V+L)，动态空间 O(V+L)，另有两份固定共享控制块。
/// @thread_safety 只借用不可变输入。暂存和预算由本次调用独占，移交前最后一次观察取消。
pub fn ordinary_intersection_published_regions_with_outer_control(
    a: &PublishedRegion,
    b: &PublishedRegion,
    cancel: CancellationToken<'_>,
    outer_control: u64,
) -> Result<PublishedOrdinaryIntersection> {
    observe(cancel)?;
    let exit = ordinary_control_bytes()?.checked_add(outer_control).ok_or_else(capacity_error)?;
    let ledger = pair_ledger(a, b, exit)?;
    run_ordinary([a, b], &ledger, cancel, |_| {}, || {})
}

pub(super) fn ordinary_control_bytes() -> Result<u64> {
    // 维度路径的报价涵盖线弧排列及出边星、材料归属扫描。另计低维载荷的
    // 写入和核验，以及跨阶段同时存活的待发布所有者和联合移交槽。
    let publication = size_of::<(
        [Result<PreparedOrdinaryIntersection<'_>>; 5], [Result<PublishedOrdinaryIntersection>; 3],
        [&Execution<'_, '_>; 3], [fn(&mut [u32]); 3], [&ResourceLedger; 3], [CancellationToken<'_>; 5],
    )>() as u64;
    [
        contact_curve_publication_control_bytes()?,
        isolated_publication_control_bytes()?,
        three_shared_results_control_cost::<u32>()?,
        publication,
    ].into_iter().try_fold(dimension_control_bytes()?, |total, cost| {
        total.checked_add(cost).ok_or_else(capacity_error)
    })
}

pub(super) fn run_ordinary(
    inputs: [&PublishedRegion; 2],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_points_freeze: fn(&mut [u32]),
    before_commit: impl FnOnce(),
) -> Result<PublishedOrdinaryIntersection> {
    let entry = observe(cancel);
    if !is_clean_entry(ledger) {
        entry?;
        return Err(invariant());
    }
    let execute = Execution { ledger, cancel, domain: LineArc };
    let result = entry.and_then(|()| execute.adapt(inputs, &|a, b| {
        let area = execute.prepare_boolean(a, b, Intersection)?;
        let curves = prepare_contact_curves([a, b], ledger, cancel, |_| {})?;
        let points = prepare_isolated_contacts([a, b], ledger, cancel, before_points_freeze)?;
        Ok(PreparedOrdinaryIntersection { area, curves, points })
    })).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel)
    });
    if result.is_err() {
        ledger.seal()?;
    }
    result
}
