use super::{carrier_key_bits, operation::Operation};
use crate::{complete_events::slots, error::{observe, overflow, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    ArcDirection, CanonicalCarrier, PointInput, PrimitiveFragment, SupportPredicates, try_sort,
};
use cosmos_numeric::quadratic_comparison_capacity;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

#[derive(Clone, Copy)]
pub(super) struct Endpoint<'a, 'n, 'd> {
    carrier: CanonicalCarrier<'a, 'n, 'd>,
    point: PointInput<'a, 'n, 'd>,
    side: usize,
    start: bool,
    wraps: bool,
}

/// @brief 直接检查两个原操作数和实际派生片段的逐载体开间覆盖。
/// @pre 前两组借自冻结规范边；每个非零片段使用相同坐标合同，位长由 H/E 覆盖。
/// @post 成功时，所有载体的每一开间在派生支撑中的覆盖次数恰好等于运算的成员值。
/// @complexity S 为三组片段数之和，L 为分量位长。最坏 O(S log(S+1) L³) 时间，
/// O(S) 端点槽与 O(L) 位独占工作。无需闭盒候选、成对重叠或构造采样点。
pub(super) fn verify<'a, 'n, 'd>(
    operation: Operation,
    [first, second, selected]: [&[PrimitiveFragment<'a, 'n, 'd>]; 3],
    [h, e]: [u64; 2],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    observe(cancel)?;
    let count = first.len().checked_add(second.len())
        .and_then(|total| total.checked_add(selected.len()))
        .and_then(|total| total.checked_mul(2)).ok_or_else(overflow)?;
    let plan = quadratic_comparison_capacity(carrier_key_bits(h)?.max(e))?;
    let mut work = slots(ledger, plan.amplitude_layout().capacity(), cancel)?;
    let mut predicates = SupportPredicates::new(work.as_mut_slice(), &plan, cancel)?;
    let mut events = BudgetedScratch::try_allocate(ledger, count)?;
    for (side, fragments) in [first, second, selected].into_iter().enumerate() {
        for &fragment in fragments {
            observe(cancel)?;
            if side == 2 {
                predicates.validate_fragment(fragment, h, e)?;
            }
            add_endpoints(fragment, side, &mut events, &mut predicates)?;
        }
    }
    let events = events.as_mut_slice();
    try_sort(events, |a, b| {
        observe(cancel)?;
        let order = predicates.carriers(a.carrier, b.carrier)?;
        if order == Ordering::Equal {
            compare_points(a, b, &mut predicates)
        } else {
            Ok(order)
        }
    })?;

    let mut start = 0;
    while let Some(first) = events.get(start) {
        observe(cancel)?;
        let mut end = start;
        let mut initial = [0usize; 3];
        while let Some(event) = events.get(end) {
            observe(cancel)?;
            if predicates.carriers(first.carrier, event.carrier)? != Ordering::Equal {
                break;
            }
            // 切口前只可能有起点排在终点之后的弧，直线从下界外的空状态开始。
            if event.wraps {
                initial[event.side] = initial[event.side].checked_add(1).ok_or_else(overflow)?;
            }
            end += 1;
        }
        check_intervals(operation, &events[start..end], initial, &mut predicates, cancel)?;
        start = end;
    }
    observe(cancel)
}

fn add_endpoints<'a, 'n, 'd>(
    fragment: PrimitiveFragment<'a, 'n, 'd>,
    side: usize,
    events: &mut BudgetedScratch<'_, Endpoint<'a, 'n, 'd>>,
    predicates: &mut SupportPredicates<'_, '_>,
) -> Result<()> {
    let carrier = fragment.into();
    let (endpoints, circle) = match fragment {
        PrimitiveFragment::Segment { endpoints, .. } => (endpoints, None),
        PrimitiveFragment::Arc { endpoints, circle, direction } => {
            require(matches!(direction, ArcDirection::Counterclockwise))?;
            (endpoints, Some(circle))
        }
    };
    let [start, end] = endpoints;
    let order = predicates.points(start, end, circle)?;
    require(order == Ordering::Less || (circle.is_some() && order == Ordering::Greater))?;
    events.push(Endpoint { carrier, point: start, side, start: true, wraps: order == Ordering::Greater })?;
    events.push(Endpoint { carrier, point: end, side, start: false, wraps: false })
}

fn compare_points(
    a: &Endpoint<'_, '_, '_>,
    b: &Endpoint<'_, '_, '_>,
    predicates: &mut SupportPredicates<'_, '_>,
) -> Result<Ordering> {
    let circle = match a.carrier {
        CanonicalCarrier::Line(_) => None,
        CanonicalCarrier::Circle(circle) => Some(circle),
    };
    predicates.points(a.point, b.point, circle)
}

/// 相同端点的入、出事件一组处理，使相邻闭片段只在开间内计数。
/// 初始状态就是圆周末点至首点的回卷开间，末端处理后必须回到该状态。
fn check_intervals(
    operation: Operation,
    events: &[Endpoint<'_, '_, '_>],
    initial: [usize; 3],
    predicates: &mut SupportPredicates<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let mut active = initial;
    check_active(operation, active)?;
    let mut cursor = 0;
    while let Some(first) = events.get(cursor) {
        let mut entering = [0usize; 3];
        let mut leaving = [0usize; 3];
        while let Some(event) = events.get(cursor) {
            observe(cancel)?;
            if compare_points(first, event, predicates)? != Ordering::Equal {
                break;
            }
            let counts = if event.start { &mut entering } else { &mut leaving };
            counts[event.side] = counts[event.side].checked_add(1).ok_or_else(overflow)?;
            cursor += 1;
        }
        for side in 0..3 {
            require(leaving[side] <= active[side])?;
            active[side] = (active[side] - leaving[side]).checked_add(entering[side])
                .ok_or_else(overflow)?;
        }
        check_active(operation, active)?;
    }
    require(active == initial)
}

fn check_active(operation: Operation, [first, second, selected]: [usize; 3]) -> Result<()> {
    let contains = match operation {
        Operation::Intersection => first == 1 && second == 1,
        Operation::Difference => first == 1 && second == 0,
        Operation::SymmetricDifference => first != second,
    };
    require(first <= 1 && second <= 1 && selected == usize::from(contains))
}
