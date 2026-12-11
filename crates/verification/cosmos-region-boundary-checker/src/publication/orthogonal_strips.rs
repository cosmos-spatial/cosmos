//! 从两份实际 Region 取正交带内的精确面积交，独立审计冻结目录。

#[path = "orthogonal_strips/check.rs"]
mod check;
#[path = "orthogonal_strips/directory.rs"]
mod directory;
#[path = "orthogonal_strips/source.rs"]
mod source;
#[path = "orthogonal_strips/source_audit.rs"]
mod source_audit;

use super::{PreparedRegion, cross_profile::{encode, slots}};
use crate::{PublishedRegion, error::{capacity_error, observe, require}, publication::{payload::Payload, shape::Shape}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::BufferLayout;
use cosmos_region_boundary::{cross_profile::NumberingWork, orthogonal_strips::{Candidate, Route, candidate, number}};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};

/// @brief 构造并独立认证两输入实际交域内有隔离正交材料带的面积交。
/// @pre 账目已登记两输入及固定退出控制，输入为已签发区域。冻结前所有候选保持本调用独占。
/// @return 资格不足返回 None，预算、取消及冻结拒绝原传。得到的载荷仍待同次调用提交。
/// @post 成功结果按规范边键编号，对输入释放自持。边和点接触没有正面积结果。
/// @complexity N 为源边数，J 为有效带数，H 为源投影与开带的命中数，R 为结果边数。
/// 时间 O((N+J+H+R) log(N+J+H+R+1))，受控动态存储 O(N+J+H+R)。
/// @thread_safety 输入只读，候选、检查暂存和发布账目均在本调用内。
pub(crate) fn prepare<'l>(
    inputs: [&PublishedRegion; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<Option<PreparedRegion<'l>>> {
    let Some(candidate) = adapt(inputs, ledger, cancel)? else {
        return Ok(None);
    };
    Ok(Some(publish_candidate(inputs, candidate, ledger, cancel, before_freeze)?))
}

fn adapt<'l>(
    inputs: [&PublishedRegion; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<Candidate<'l>>> {
    let Some(a) = source::read(inputs[0], ledger, cancel)? else { return Ok(None); };
    let Some(b) = source::read(inputs[1], ledger, cancel)? else { return Ok(None); };
    candidate([a.as_slice(), b.as_slice()], ledger, cancel)
}

fn publish_candidate<'l>(
    inputs: [&PublishedRegion; 2], Candidate { route, mut edges, walks }: Candidate<'l>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>, before_freeze: impl FnOnce(&mut [u32]),
) -> Result<PreparedRegion<'l>> {
    let (owner, width, shape) = {
        let count = edges.as_slice().len();
        let components = walks.checked_add(1).ok_or_else(capacity_error)?;
        let shape = Shape::from_counts(count, count, walks, components)?;
        let ends_count = count.checked_mul(2).ok_or_else(capacity_error)?;
        let mut ends = slots(ledger, ends_count, cancel)?;
        let mut points = slots(ledger, count, cancel)?;
        let mut records = slots(ledger, count, cancel)?;
        let mut walk_records = slots(ledger, count, cancel)?;
        let mut component_records = slots(ledger, components, cancel)?;
        let mut mapping = slots(ledger, components, cancel)?;
        let mut members = slots(ledger, count.checked_add(walks).ok_or_else(capacity_error)?, cancel)?;
        let boundary = number(edges.as_mut_slice(), walks, NumberingWork {
            ends: ends.as_mut_slice(), points: points.as_mut_slice(), edges: records.as_mut_slice(),
            walks: walk_records.as_mut_slice(), components: component_records.as_mut_slice(),
            mapping: mapping.as_mut_slice(), members: members.as_mut_slice(),
        }, cancel)?;
        require(boundary.walks.len() == walks)?;
        let width = encode::write(&boundary, walks, shape, None, cancel)?;
        let layout = BufferLayout::for_capacity(u64::try_from(width).map_err(|_| capacity_error())?)?;
        let mut owner = BudgetedBuffer::try_allocate(ledger, layout)?;
        {
            let mut loan = owner.loan();
            loan.fill_to(width, 0, cancel)?;
            let words = loan.as_mut_slice();
            require(encode::write(&boundary, walks, shape, Some(words), cancel)? == width)?;
            before_freeze(words);
        }
        (owner, width, shape)
    };
    drop(edges);
    let frozen = owner.freeze(width).map_err(|(error, _owner)| error)?;
    check::verify(inputs, route, &Payload { shape, words: frozen.as_slice() }, ledger, cancel)?;
    observe(cancel)?;
    let words = frozen.try_prepare_shared().map_err(|(error, _owner)| error)?;
    Ok(PreparedRegion { words, shape })
}

/// 建造、编号、冻结、检查及移交的保守固定控制和。随输入或成品增长的容量由 Runtime 逐项计量。
pub(crate) fn control_bytes() -> Result<u64> {
    use cosmos_memory::{Building, Frozen};
    use cosmos_region_boundary::{
        cross_profile::{BoundaryEdge, NumberedBoundary, Vertex},
        orthogonal_strips::{Bounds, Extent, Range, Wall},
        window_clip::{ClipRational as Q, ClipX},
    };
    use cosmos_runtime::{BudgetedScratch, LedgerSnapshot, PreparedResult};
    use core::mem::size_of;
    let fixed = size_of::<(
        [Candidate<'_>; 6], [Extent; 24], [Bounds; 30], [Range; 24], [Wall; 16],
        [BudgetedScratch<'_, BoundaryEdge>; 12], [BudgetedScratch<'_, usize>; 30],
        [BudgetedBuffer<'_, u32, Building>; 4], [BudgetedBuffer<'_, u32, Frozen>; 4], [PreparedResult<'_, u32>; 4],
        [NumberingWork<'_>; 4], [NumberedBoundary<'_>; 4], [Shape; 10], [Payload<'_>; 6],
        [BufferLayout<u32>; 6], [crate::publication::encode::Writer<'_, '_>; 4],
        [crate::PublishedRegionEdge<'_>; 12], [crate::PublishedRegionWalk<'_>; 6],
        [crate::PublishedRegionComponent<'_>; 6], [crate::RegionPoint<'_>; 10], [crate::RegionRational<'_>; 26],
        [BoundaryEdge; 16], [Vertex; 20], [Q; 80], [ClipX; 24], [i128; 32], [usize; 160],
        [LedgerSnapshot; 6], [ResourceLedger; 3], [CancellationToken<'_>; 24],
        [Result<Option<PreparedRegion<'_>>>; 8], [[&PublishedRegion; 2]; 10], [Route; 8],
    )>() as u64;
    cosmos_runtime::resource_entry_control_cost::<u32>()?
        .checked_add(cosmos_runtime::shared_result_control_cost::<u32>()?)
        .and_then(|total| total.checked_add(fixed)).ok_or_else(capacity_error)
}

#[cfg(test)]
#[path = "orthogonal_strips/mutation_tests.rs"]
mod mutation_tests;
