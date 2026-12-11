//! 已发布区域的异色对称投影求交，认证直接绑定两份原输入与冻结目录。

#[path = "cross_profile/check.rs"]
mod check;
#[path = "cross_profile/encode.rs"]
pub(in crate::publication) mod encode;
#[path = "cross_profile/source.rs"]
mod source;

use crate::{PublishedRegion, error::{capacity_error, observe, rejected}, publication::{PreparedRegion, payload::Payload, shape::Shape}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_region_boundary::cross_profile::{Band, BoundaryEdge, Endpoint, NumberingWork, build_boundary, connect_boundary, number, visit_pairs};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger};

/// @brief 由真实发布输入截取跨输入投影带，冻结并独立核对其规范区域目录。
/// @return 未识别或证明域不足返回 None。已确认的资源、取消与拒绝错误直接退出。
/// @complexity N 为原边数，M 为正材料投影切分数。时间 O((N+M) log(N+M+1))，
/// 暂存随原游走、候选切分、结果规模和精确数值字数增长。
/// @thread_safety 仅借用不可变原区域，所有动态控制和载荷在本次账目内独占。
pub(crate) fn prepare<'l>(
    inputs: [&PublishedRegion; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<Option<PreparedRegion<'l>>> {
    let Some(a) = source::read(inputs[0], 0, ledger, cancel)? else { return Ok(None); };
    let Some(b) = source::read(inputs[1], 1, ledger, cancel)? else { return Ok(None); };
    let projections = [a.projection(), b.projection()];
    // 每个壳最多四个投影端点，每个孔两个。全部粗区间合计至多 4W，每个最多 8 个异色根。
    let bound = inputs[0].walk_count().checked_add(inputs[1].walk_count())
        .and_then(|n| n.checked_mul(36)).ok_or_else(capacity_error)?;
    let mut bands = BudgetedScratch::try_allocate(ledger, bound)?;
    if !visit_pairs(projections, cancel, |pair| pair.visit_bands(cancel, |band| bands.push(band)))? {
        return Ok(None);
    }
    let limit = bands.as_slice().len().checked_mul(4).ok_or_else(capacity_error)?;
    let mut atomic = BudgetedScratch::try_allocate(ledger, limit)?;
    let Some(counts) = build_boundary(bands.as_slice(), cancel, |edge| atomic.push(edge))? else { return Ok(None); };
    drop(bands);
    let count = atomic.as_slice().len();
    let mut canonical = BudgetedScratch::try_allocate(ledger, count)?;
    let mut ends = slots(ledger, count.checked_mul(2).ok_or_else(capacity_error)?, cancel)?;
    if !connect_boundary(atomic.as_slice(), ends.as_mut_slice(),
        slots::<usize>(ledger, count, cancel)?.as_mut_slice(), slots::<u8>(ledger, count, cancel)?.as_mut_slice(),
        cancel, |edge| canonical.push(edge))? { return Ok(None); }
    drop(atomic);
    let count = canonical.as_slice().len();
    for edge in canonical.as_slice() {
        observe(cancel)?;
        if edge.vertices.into_iter().any(|p| p.coordinates().is_none()) { return Ok(None); }
    }
    let components = counts[0].checked_add(counts[1]).and_then(|n| n.checked_add(1)).ok_or_else(capacity_error)?;
    let mut points = slots(ledger, count, cancel)?;
    let mut edges = slots(ledger, count, cancel)?;
    let mut walks = slots(ledger, count, cancel)?;
    let mut component_data = slots(ledger, components, cancel)?;
    let mut mapping = slots(ledger, components, cancel)?;
    let mut members = slots(ledger, count.checked_mul(2).ok_or_else(capacity_error)?, cancel)?;
    let numbered = number(canonical.as_mut_slice(), counts, NumberingWork {
        ends: &mut ends.as_mut_slice()[..count * 2], points: points.as_mut_slice(),
        edges: edges.as_mut_slice(), walks: walks.as_mut_slice(), components: component_data.as_mut_slice(),
        mapping: mapping.as_mut_slice(), members: members.as_mut_slice(),
    }, cancel)?;
    let shape = Shape::from_counts(numbered.point_count(), numbered.edges.len(), numbered.walks.len(), components)?;
    let width = encode::write(&numbered, counts[0], shape, None, cancel)?;
    let capacity = BufferLayout::for_capacity(u64::try_from(width).map_err(|_| capacity_error())?)?;
    let mut owner = BudgetedBuffer::try_allocate(ledger, capacity)?;
    {
        let mut loan = owner.loan();
        loan.fill_to(width, 0, cancel)?;
        let output = loan.as_mut_slice();
        if encode::write(&numbered, counts[0], shape, Some(output), cancel)? != width { return Err(rejected()); }
        before_freeze(output);
    }
    let frozen = owner.freeze(width).map_err(|(error, _owner)| error)?;
    let payload = Payload { shape, words: frozen.as_slice() };
    check::verify(inputs, projections, canonical.as_slice(), &payload, ledger, cancel)?;
    observe(cancel)?;
    let words = frozen.try_prepare_shared().map_err(|(error, _owner)| error)?;
    Ok(Some(PreparedRegion { words, shape }))
}

pub(super) fn slots<'l, T: Default>(ledger: &'l ResourceLedger, len: usize, cancel: CancellationToken<'_>) -> Result<BudgetedScratch<'l, T>> {
    observe(cancel)?;
    let mut result = BudgetedScratch::try_allocate(ledger, len)?;
    for _ in 0..len {
        observe(cancel)?;
        result.push(T::default())?;
    }
    Ok(result)
}

/// 具名阶段固定控制对象的保守和。动态投影片、点边索引和冻结字数组分别据实计量。
pub(crate) fn control_bytes() -> Result<u64> {
    use core::mem::size_of;
    use cosmos_region_boundary::{cross_profile::{Contour, Curve, DirectedEdge, NumberedBoundary, ProfileSide, SourcePair, Vertex}, window_clip::{ClipRational, ClipX}};
    let controls = size_of::<(
        [source::Source<'_>; 4], [ResourceLedger; 3], [Result<PreparedRegion<'_>>; 4],
        [BudgetedScratch<'_, usize>; 28], [BudgetedScratch<'_, Endpoint>; 8],
        [BudgetedBuffer<'_, u32, Building>; 4], [BudgetedBuffer<'_, u32, Frozen>; 4], [PreparedResult<'_, u32>; 4],
        [NumberingWork<'_>; 3], [NumberedBoundary<'_>; 4], [Shape; 12], [Payload<'_>; 5],
        [Contour; 14], [Band; 12], [DirectedEdge; 14], [SourcePair<'_>; 5], [ProfileSide; 32],
        [BoundaryEdge; 12], [Curve; 24], [Vertex; 32], [ClipRational; 96], [ClipX; 24], [i128; 64],
        [CancellationToken<'_>; 18], [usize; 200],
    )>() as u64;
    cosmos_runtime::resource_entry_control_cost::<u32>()?
        .checked_add(cosmos_runtime::shared_result_control_cost::<u32>()?)
        .and_then(|n| n.checked_add(controls))
        .and_then(|n| n.checked_add(check::control_bytes())).ok_or_else(capacity_error)
}
