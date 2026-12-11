use super::select;
use crate::{complete_events::slots, error::{observe, overflow, rejected, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{PointInput, PrimitiveFragment, RationalCircleInput, SupportPredicates, try_sort};
use cosmos_numeric::quadratic_comparison_capacity;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

/// 一条规范边与对侧的非零闭重叠分量。编号只在本次两侧投影批内有效。
pub(super) struct Cut<'a, 'n, 'd> {
    edge: usize,
    endpoints: [PointInput<'a, 'n, 'd>; 2],
}

/// @brief 从指定侧的规范边扣除对侧同载体非零重叠，返回剩余开曲段的闭包。
/// @pre 两侧规范边使用同一坐标合同，同侧同载体开部互斥。H/E 覆盖真实分量位长。
/// @post 有序差只保留第一侧。对称差在同一次闭盒访问中登记两侧扣段。圆弧保持
/// CCW 和真实载体，端点借自两输入。单点重叠不产生扣段。
/// @complexity N 为输入规范边总数，K 为异侧闭盒候选数，L 为分量位长。
/// O((N log(N+1) + K)L³ + K log(N+1)) 时间，O(N) 槽和 O(L) 位工作区。
/// @thread_safety 调用内独占暂存及其账目，输入只读。
pub(super) fn collect<'l, 'a, 'n, 'd>(
    fragments: &[PrimitiveFragment<'a, 'n, 'd>],
    first_count: usize,
    both_sides: bool,
    [h, e]: [u64; 2],
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, PrimitiveFragment<'a, 'n, 'd>>> {
    observe(cancel)?;
    // 每个共段从一条输入规范边的真实起点出发，正向开部在两侧各属唯一边。
    let capacity = fragments.len().checked_mul(if both_sides { 2 } else { 1 }).ok_or_else(overflow)?;
    let mut cuts = BudgetedScratch::try_allocate(ledger, capacity)?;
    select::visit_components(fragments, first_count, [h, e], ledger, cancel, |[left, right], fragment| {
        let endpoints = interval(fragment).0;
        cuts.push(Cut { edge: left, endpoints })?;
        if both_sides {
            cuts.push(Cut { edge: right, endpoints })?;
        }
        Ok(())
    })?;

    let plan = quadratic_comparison_capacity(h.max(e))?;
    let mut work = slots(ledger, plan.amplitude_layout().capacity(), cancel)?;
    let mut predicates = SupportPredicates::new(work.as_mut_slice(), &plan, cancel)?;
    let kept = if both_sides { fragments } else { &fragments[..first_count] };
    let cuts = cuts.as_mut_slice();
    try_sort(cuts, |left, right| {
        observe(cancel)?;
        let order = left.edge.cmp(&right.edge);
        if order != Ordering::Equal {
            return Ok(order);
        }
        let ([origin, _], circle) = interval(kept[left.edge]);
        compare_forward(origin, circle, [left.endpoints[0], right.endpoints[0]], &mut predicates)
    })?;

    // 对每个选中侧，缺口起点来自同侧输入边起点或对侧输入边终点。该起点正向的
    // 开部同载体只有一个归属，故每侧的缺口总数不超过两侧输入边数之和。
    let mut retained = BudgetedScratch::try_allocate(ledger, capacity)?;
    let mut cuts = cuts.iter().peekable();
    for (edge, &fragment) in kept.iter().enumerate() {
        observe(cancel)?;
        let ([origin, end], circle) = interval(fragment);
        let mut compare = |a, b| compare_forward(origin, circle, [a, b], &mut predicates);
        let mut start = origin;
        while let Some(cut) = cuts.next_if(|cut| cut.edge == edge) {
            observe(cancel)?;
            let [cut_start, cut_end] = cut.endpoints;
            push_gap(&mut retained, fragment, [start, cut_start], compare(start, cut_start)?)?;
            start = cut_end;
        }
        push_gap(&mut retained, fragment, [start, end], compare(start, end)?)?;
    }
    require(cuts.next().is_none())?;
    Ok(retained)
}

fn interval<'a, 'n, 'd>(
    fragment: PrimitiveFragment<'a, 'n, 'd>,
) -> ([PointInput<'a, 'n, 'd>; 2], Option<RationalCircleInput<'a, 'n, 'd>>) {
    match fragment {
        PrimitiveFragment::Segment { endpoints, .. } => (endpoints, None),
        PrimitiveFragment::Arc { endpoints, circle, .. } => (endpoints, Some(circle)),
    }
}

/// 将精确全局角序旋转到 A 的真实起点。原切口之前的端点排在旋转次序末尾，
/// 因而扣段可以跨原切口，所有排序和缺口仍只用真实端点。直线沿精确字典序。
fn compare_forward(
    origin: PointInput<'_, '_, '_>,
    circle: Option<RationalCircleInput<'_, '_, '_>>,
    [left, right]: [PointInput<'_, '_, '_>; 2],
    predicates: &mut SupportPredicates<'_, '_>,
) -> Result<Ordering> {
    if circle.is_some() {
        let left_before = predicates.points(left, origin, circle)? == Ordering::Less;
        let right_before = predicates.points(right, origin, circle)? == Ordering::Less;
        let order = left_before.cmp(&right_before);
        if order != Ordering::Equal {
            return Ok(order);
        }
    }
    predicates.points(left, right, circle)
}

fn push_gap<'a, 'n, 'd>(
    retained: &mut BudgetedScratch<'_, PrimitiveFragment<'a, 'n, 'd>>,
    fragment: PrimitiveFragment<'a, 'n, 'd>,
    endpoints: [PointInput<'a, 'n, 'd>; 2],
    order: Ordering,
) -> Result<()> {
    match order {
        Ordering::Equal => return Ok(()),
        Ordering::Greater => return Err(rejected()),
        Ordering::Less => {}
    }
    retained.push(match fragment {
        PrimitiveFragment::Segment { line, .. } => PrimitiveFragment::Segment { line, endpoints },
        PrimitiveFragment::Arc { circle, direction, .. } =>
            PrimitiveFragment::Arc { circle, endpoints, direction },
    })
}
