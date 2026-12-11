use crate::{
    CheckedEventEmbedding, PreparedSupport, ProjectionEdge, PublishedGeometryProjection,
    SupportCarrier, SupportPoint, complete_events::slots, error::{observe, overflow, rejected},
    publish::prepare_disjoint_common_curves,
    support_intersection::regular::prepare_checked_intersection, with_projected_fragments,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, CanonicalCarrier, EventMerge, PrimitiveFragment, QuadraticInputLimbs};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::size_of;

/// @brief 由同一份已核事件的双侧共同开边构造接续可用的正则交支撑。
/// @pre `inputs` 是形成该事件的同一实际投影。两侧按原规范边号连续排布。
/// @post 只投影共边的真实闭端点，二次根和解析载体保持精确。独立开间覆盖核对后才发布。
/// @complexity E、J、V、M 分别为全部边、边来源、事件点、共边数。选择及端点编号
/// 用 O(E+J+V) 时间和 O(V+M) 槽。精确重借和规范化只处理 M 条共边及其实际端点。
/// @thread_safety 调用拥有全部暂存，待发布载荷与该调用的账目绑定。
pub(super) fn prepare<'l>(
    checked: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    inputs: [&[PrimitiveFragment<'_, '_, '_>]; 2],
    bits: [u64; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedSupport<'l>> {
    let [left, right] = inputs;
    if let Some(prepared) = prepare_disjoint_common_curves(checked, left.len(), bits[0], ledger, cancel)? {
        return Ok(prepared);
    }
    with_common_curves(checked, left.len(), ledger, cancel, |curves, [h, e]| {
        prepare_checked_intersection([left, right, curves], [bits[0].max(h), bits[1].max(e)], ledger, cancel)
    })
}

/// 投影视图和端点重借均限于消费作用域。无共边时无需建立点号表。
pub(super) fn with_common_curves<T>(
    checked: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>, split: usize,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    consume: impl FnOnce(&[PrimitiveFragment<'_, '_, '_>], [u64; 2]) -> Result<T>,
) -> Result<T> {
    let events = checked.events();
    with_selected_curves(events, ledger, cancel, |emit| visit_common_edges(events, split, cancel, emit),
        |_, _| Ok(()), consume)
}

/// 复用已核事件的端点和载体，只重借由本 crate 具名运算选中的原子边。
pub(in crate::support_intersection::isolated) fn with_selected_curves<T>(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    mut visit: impl FnMut(&mut dyn FnMut(usize) -> Result<()>) -> Result<()>,
    verify: impl FnOnce(&[SelectedEdge], &[usize]) -> Result<()>,
    consume: impl FnOnce(&[PrimitiveFragment<'_, '_, '_>], [u64; 2]) -> Result<T>,
) -> Result<T> {
    let mut count = 0usize;
    visit(&mut |_| {
        count = count.checked_add(1).ok_or_else(overflow)?;
        Ok(())
    })?;
    if count == 0 {
        verify(&[], &[])?;
        return consume(&[], [1, 1]);
    }
    let mut point_ids = BudgetedScratch::try_allocate(ledger, count.checked_mul(2).ok_or_else(overflow)?.min(events.point_count()))?;
    let mut edges = BudgetedScratch::try_allocate(ledger, count)?;
    {
        let mut ids = slots::<Option<usize>>(ledger, events.point_count(), cancel)?;
        visit(&mut |edge| {
            let [start, end] = events.edge(edge).ok_or_else(rejected)?.endpoints();
            let mut compact = |point: usize| {
                let id = ids.as_mut_slice().get_mut(point).ok_or_else(rejected)?;
                if let Some(value) = *id {
                    return Ok(value);
                }
                let value = point_ids.as_slice().len();
                point_ids.push(point)?;
                *id = Some(value);
                Ok(value)
            };
            edges.push(SelectedEdge { edge, endpoints: [compact(start)?, compact(end)?] })
        })?;
    }
    verify(edges.as_slice(), point_ids.as_slice())?;
    let selected = CurveProjection { events, point_ids: point_ids.as_slice(), edges: edges.as_slice() };
    with_projected_fragments(&[selected], ledger, cancel, consume)
}

/// 选边目录、稠密点号及回调的定长控制。输入规模槽另计。
pub(in crate::support_intersection::isolated) fn selection_control_bytes() -> usize {
    size_of::<(
        [CurveProjection<'_, '_, '_, '_, '_, '_>; 3], [BudgetedScratch<'_, usize>; 2],
        [BudgetedScratch<'_, SelectedEdge>; 2], [BudgetedScratch<'_, Option<usize>>; 2],
        [&[SelectedEdge]; 3], [&[usize]; 3], [Option<SelectedEdge>; 2],
        [&mut dyn FnMut(usize) -> Result<()>; 3], [usize; 18], [Result<usize>; 8], [Result<()>; 4],
    )>()
}

/// 已检来源不变式确保双侧共同开边恰是正则交的非零部分。
fn visit_common_edges(
    events: &EventMerge<'_, '_, '_, '_, '_>, split: usize, cancel: CancellationToken<'_>,
    mut emit: impl FnMut(usize) -> Result<()>,
) -> Result<()> {
    for edge in 0..events.edge_count() {
        observe(cancel)?;
        let mut sides = [false; 2];
        for (source, _) in events.edge_sources(edge).ok_or_else(rejected)? {
            observe(cancel)?;
            let contour = events.source(source).ok_or_else(rejected)?.contour();
            sides[usize::from(contour >= split)] = true;
            if sides[0] && sides[1] {
                emit(edge)?;
                break;
            }
        }
    }
    Ok(())
}

pub(in crate::support_intersection::isolated) struct SelectedEdge {
    pub(in crate::support_intersection::isolated) edge: usize,
    pub(in crate::support_intersection::isolated) endpoints: [usize; 2],
}

pub(super) struct CurveProjection<'r, 'b, 'o, 'a, 'n, 'd> {
    events: &'r EventMerge<'b, 'o, 'a, 'n, 'd>,
    point_ids: &'r [usize],
    edges: &'r [SelectedEdge],
}

impl PublishedGeometryProjection for CurveProjection<'_, '_, '_, '_, '_, '_> {
    fn point_count(&self) -> usize { self.point_ids.len() }
    fn edge_count(&self) -> usize { self.edges.len() }

    fn point_limbs(&self, index: usize, cancel: CancellationToken<'_>) -> Result<[QuadraticInputLimbs<'_>; 2]> {
        observe(cancel)?;
        let point = *self.point_ids.get(index).ok_or_else(rejected)?;
        let point = self.events.point(point).ok_or_else(rejected)?;
        Ok(SupportPoint::from_intersection(&point).0.map(Into::into))
    }

    fn visit_edges<'a>(
        &'a self, cancel: CancellationToken<'_>, mut visit: impl FnMut(ProjectionEdge<'a>) -> Result<()>,
    ) -> Result<()> {
        for &SelectedEdge { edge, endpoints } in self.edges {
            observe(cancel)?;
            let edge = self.events.edge(edge).ok_or_else(rejected)?;
            let carrier = self.events.source_fragment(edge.carrier_source()).ok_or_else(rejected)?;
            let (terms, direction) = match SupportCarrier::from(CanonicalCarrier::from(carrier)) {
                SupportCarrier::Line { a, b, c } => ([a, b, c], None),
                SupportCarrier::Circle { h, k, radius_squared } =>
                    ([h, k, radius_squared], Some(ArcDirection::Counterclockwise)),
            };
            visit(ProjectionEdge { coefficients: terms.map(Into::into), endpoints, direction })?;
        }
        Ok(())
    }
}
