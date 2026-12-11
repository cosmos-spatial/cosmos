use super::Vertex;
use crate::{complete_events::slots, error::{observe, rejected, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{CanonicalCarrier, EventMerge, SupportPredicates, try_sort};
use cosmos_numeric::quadratic_comparison_capacity;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

/// 已选圆弧先按真实 (h,k,r²) 比较，再按实际 CCW 两端的精确点秩比较。代表来源号
/// 不是圆组号，同圆跨切口也不能交换端点。直段由上层直接按首端点秩写入。
pub(super) fn sort_arcs<'l>(
    events: &EventMerge<'_, '_, '_, '_, '_>, vertices: &[Vertex], count: usize, carrier_bits: u64,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, [usize; 2]>> {
    let mut arcs = BudgetedScratch::try_allocate(ledger, count)?;
    if count == 0 { return Ok(arcs); }
    for vertex in vertices {
        observe(cancel)?;
        if vertex.arc { arcs.push(vertex.start.ok_or_else(rejected)?)?; }
    }
    with_comparison(carrier_bits, ledger, cancel, |predicates| {
        try_sort(arcs.as_mut_slice(), |a, b| compare(events, [a[0], b[0]], predicates, cancel))
    })?;
    Ok(arcs)
}

/// 只检查冻结结果推回的实际圆弧行次序。它与构造侧的候选排序表没有借用关系。
pub(super) fn verify_arcs(
    events: &EventMerge<'_, '_, '_, '_, '_>, arcs: &[usize], carrier_bits: u64,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    if arcs.len() < 2 { return Ok(()); }
    with_comparison(carrier_bits, ledger, cancel, |predicates| {
        for pair in arcs.windows(2) {
            require(compare(events, [pair[0], pair[1]], predicates, cancel)? == Ordering::Less)?;
        }
        Ok(())
    })
}

fn with_comparison<T>(
    carrier_bits: u64, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    consume: impl FnOnce(&mut SupportPredicates<'_, '_>) -> Result<T>,
) -> Result<T> {
    let plan = quadratic_comparison_capacity(carrier_bits)?;
    let mut work = slots(ledger, plan.amplitude_layout().capacity(), cancel)?;
    consume(&mut SupportPredicates::new(work.as_mut_slice(), &plan, cancel)?)
}

fn compare(
    events: &EventMerge<'_, '_, '_, '_, '_>, [left, right]: [usize; 2],
    predicates: &mut SupportPredicates<'_, '_>, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    observe(cancel)?;
    let edge = |id| events.edge(id).ok_or_else(rejected);
    let [left, right] = [edge(left)?, edge(right)?];
    let carrier = |id| {
        let result = CanonicalCarrier::from(events.source_fragment(id).ok_or_else(rejected)?);
        require(matches!(result, CanonicalCarrier::Circle(_)))?;
        Ok(result)
    };
    let order = predicates.carriers(carrier(left.carrier_source())?, carrier(right.carrier_source())?)?;
    Ok(order.then_with(|| left.endpoints().cmp(&right.endpoints())))
}
