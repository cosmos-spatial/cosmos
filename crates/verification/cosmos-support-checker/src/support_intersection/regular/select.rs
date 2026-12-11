use super::carrier_key_bits;
use crate::{complete_events::slots, error::{observe, rejected, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    FragmentCandidateWorkspace, OverlapComponent, PrimitiveFragment, fragment_candidate_capacity,
    qualified_same_carrier_overlap, same_carrier_overlap_capacity, visit_cross_qualified_candidates,
};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::ops::ControlFlow;

/// 收集两侧的全部非零重叠分量。公共开部的每个连通分量从至少一侧规范边的
/// 起点出发。其正向开部在两侧各自只属于一条边，故分量总数不超过输入边数。
pub(super) fn collect<'l, 'a, 'n, 'd>(
    fragments: &[PrimitiveFragment<'a, 'n, 'd>],
    first_count: usize,
    [h, e]: [u64; 2],
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, PrimitiveFragment<'a, 'n, 'd>>> {
    observe(cancel)?;
    let mut selected = BudgetedScratch::try_allocate(ledger, fragments.len())?;
    visit_components(fragments, first_count, [h, e], ledger, cancel, |_, fragment| {
        selected.push(fragment)
    })?;
    Ok(selected)
}

/// @brief 访问每个异侧闭盒对的全部非零重叠分量及两侧规范边在投影批中的编号。
/// @pre 两侧为同一坐标合同下的规范边，各侧同载体开部互斥。
/// @post 载体和端点仅借原输入，线段端点按字典序，圆弧为逆时针；忽略点交。
/// @complexity N 为输入边数，K 为异侧闭盒候选数，L 为输入位长。除回调外需
/// O((N log(N+1) + K)L³ + K log(N+1)) 时间、O(N) 槽和 O(L) 位幅值。
pub(super) fn visit_components<'a, 'n, 'd>(
    fragments: &[PrimitiveFragment<'a, 'n, 'd>],
    first_count: usize,
    [h, e]: [u64; 2],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    mut emit: impl FnMut([usize; 2], PrimitiveFragment<'a, 'n, 'd>) -> Result<()>,
) -> Result<()> {
    use PrimitiveFragment::{Arc, Segment};

    let capacity = fragment_candidate_capacity(fragments.len(), h, e)?;
    let overlap = same_carrier_overlap_capacity(carrier_key_bits(h)?, e)?;
    let mut work = slots(ledger, overlap.workspace_layout().capacity(), cancel)?;
    let complete = visit_cross_qualified_candidates(
        fragments, first_count, FragmentCandidateWorkspace {
            bounds: slots(ledger, capacity.bounds_slots(), cancel)?.as_mut_slice(),
            events: slots(ledger, capacity.event_slots(), cancel)?.as_mut_slice(),
            tree: slots(ledger, capacity.cross_tree_slots()?, cancel)?.as_mut_slice(),
            workspace: slots(ledger, capacity.workspace_layout().capacity(), cancel)?.as_mut_slice(),
        }, &capacity, cancel, |pair, originals| {
            let Some(hit) = qualified_same_carrier_overlap(originals, work.as_mut_slice(), &overlap, cancel)? else {
                return Ok(ControlFlow::Continue(()));
            };
            for index in 0..hit.len() {
                let fragment = match hit.get(index).ok_or_else(rejected)? {
                    OverlapComponent::Point(_) => continue,
                    OverlapComponent::Segment(segment) => Segment {
                        line: segment.line(), endpoints: segment.endpoints(),
                    },
                    OverlapComponent::Arc(arc) => Arc {
                        circle: arc.circle(), endpoints: arc.endpoints(), direction: arc.direction(),
                    },
                };
                emit(pair, fragment)?;
            }
            Ok(ControlFlow::Continue(()))
        },
    )?;
    require(complete.is_continue())
}
