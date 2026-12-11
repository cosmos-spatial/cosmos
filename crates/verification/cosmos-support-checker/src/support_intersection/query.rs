use super::{SupportIntersectionDimension, control::control_bytes, input::with_fragments};
use crate::{PublishedSupport, complete_events::slots, error::{observe, overflow}, publish::is_clean_entry};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{
    FragmentCandidateWorkspace, FragmentIntersectionComponent, PrimitiveFragment,
    fragment_candidate_capacity, fragment_pair_capacity, qualified_fragment_pair_intersection,
    fragment_pair_recheck_layouts, visit_cross_qualified_candidates,
};
use cosmos_runtime::ResourceLedger;
use core::{ops::ControlFlow, ptr};

pub(super) const WORKING_SET_LIMIT: u64 = 16 * 1024 * 1024 * 1024;

/// @brief 判定两份已发布一维支撑的普通交最高维，包含原闭片段端点。
/// @pre 两输入使用同一坐标单位、坐标系及平面方向，允许为空或引用同一结果。
/// @param cancel 借读、扫描、单对求交及提交时观察的取消信号。
/// @return 空、仅含点，或含至少一条非零闭线段或解析闭圆弧。结果按值返回。
/// 精确容量、预算、实际分配与取消错误分别原传。调用的受控工作集上限为 16 GiB。
/// @note 原遍历方向、重数及同侧接触不参与交集判定。保留有理载体和二次端点，
/// 相切、共端和同圆多分量均按真实闭片段求交判定。找到公共曲段可结束候选访问。
/// @complexity N 为两边数之和，K 为实际访问的异侧闭盒候选数，L 为最大分量位长。
/// 最坏时间 O((N log(N+1) + K) L³ + K log(N+1))，暂存 O(N) 槽与 O(L) 位幅值。
/// @thread_safety 输入只读，账目及暂存由当前调用独占。清理和封账后再次观察取消。
pub fn intersection_dimension_published_supports(
    a: &PublishedSupport,
    b: &PublishedSupport,
    cancel: CancellationToken<'_>,
) -> Result<SupportIntersectionDimension> {
    intersection_dimension_published_supports_with_outer_control(a, b, cancel, 0)
}

/// 计入应用包装层的固定控制后查询普通交最高维。
pub fn intersection_dimension_published_supports_with_outer_control(
    a: &PublishedSupport, b: &PublishedSupport, cancel: CancellationToken<'_>, outer_control: u64,
) -> Result<SupportIntersectionDimension> {
    observe(cancel)?;
    let fixed = control_bytes()?.checked_add(outer_control).ok_or_else(overflow)?;
    let ledger = ResourceLedger::new(borrowed_bytes(a, b)?, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    run([a, b], &ledger, cancel, || {})
}

pub(super) fn borrowed_bytes(a: &PublishedSupport, b: &PublishedSupport) -> Result<u64> {
    let first = a.borrowed_bytes()?;
    if ptr::eq(a, b) {
        return Ok(first);
    }
    first.checked_add(b.borrowed_bytes()?).ok_or_else(overflow)
}

pub(super) fn run(
    inputs: [&PublishedSupport; 2],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_return: impl FnOnce(),
) -> Result<SupportIntersectionDimension> {
    use SupportIntersectionDimension::{Curve, Empty};
    let entry = observe(cancel);
    if !is_clean_entry(ledger) {
        entry?;
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let [a, b] = inputs;
    let dimension = entry.and_then(|()| {
        let first_count = a.edge_count();
        if first_count == 0 || b.edge_count() == 0 {
            return Ok(Empty);
        }
        // 发布支撑的每一条边都是非零闭片段。同一对象自身即提供维度一见证。
        if ptr::eq(a, b) {
            return Ok(Curve);
        }
        with_fragments(&inputs, ledger, cancel, |fragments, bits| {
            classify(fragments, first_count, bits, ledger, cancel)
        })
    });
    ledger.seal()?;
    let dimension = dimension?;
    before_return();
    observe(cancel)?;
    Ok(dimension)
}

/// 全程只保留当前候选的交分量和已有最高维。只有发现非零曲段才可结束扫描。
fn classify(
    fragments: &[PrimitiveFragment<'_, '_, '_>],
    first_count: usize,
    [h, e]: [u64; 2],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<SupportIntersectionDimension> {
    use SupportIntersectionDimension::{Curve, Empty, PointsOnly};
    use FragmentIntersectionComponent::{Arc, Point, Segment};
    let capacity = fragment_candidate_capacity(fragments.len(), h, e)?;
    let (work_words, output_words, _) = fragment_pair_recheck_layouts(h, e)?;
    let mut pair_work = slots(ledger, work_words, cancel)?;
    let mut pair_output = slots(ledger, output_words, cancel)?;
    let mut highest = Empty;
    let stopped = visit_cross_qualified_candidates(
        fragments, first_count, FragmentCandidateWorkspace {
            bounds: slots(ledger, capacity.bounds_slots(), cancel)?.as_mut_slice(),
            events: slots(ledger, capacity.event_slots(), cancel)?.as_mut_slice(),
            tree: slots(ledger, capacity.cross_tree_slots()?, cancel)?.as_mut_slice(),
            workspace: slots(ledger, capacity.workspace_layout().capacity(), cancel)?.as_mut_slice(),
        }, &capacity, cancel, |_, [first, second]| {
            let plan = fragment_pair_capacity(first.fragment(), second.fragment(), h, e)?;
            let hit = qualified_fragment_pair_intersection(
                first, second, pair_work.as_mut_slice(), pair_output.as_mut_slice(), &plan, cancel,
            )?;
            for index in 0..hit.len() {
                match hit.get(index).ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))? {
                    Point(_) => highest = PointsOnly,
                    Segment(_) | Arc(_) => return Ok(ControlFlow::Break(())),
                }
            }
            Ok(ControlFlow::Continue(()))
        },
    )?;
    Ok(if stopped.is_break() { Curve } else { highest })
}
