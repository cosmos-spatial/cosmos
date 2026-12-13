//! 同次排列的逐线边开段与两端归属。对外目录同时绑定两份已发布输入。
mod components;
pub use components::{PublishedWireComponentPartition, WireComponentSpan, partition_wire_components};
pub use components::{PublishedWireSourcePartition, WireSourceSpan, trace_wire_sources};
pub use components::{PublishedWireSourceOrder, WireSourceVisit, WireVisitBoundary};
pub use components::{PublishedWireVisitReport, published_wire_visits};
mod encode;
mod table;
mod verify;
#[cfg(test)]
mod tests;

use super::{Geometry, Input, Mixed, PublishedErosionCurves, PublishedSupport, WORKING_SET_LIMIT,
    admit, arrange, cancel_at, capacity_error, erosion, filled, observe, observe_at, require, size_of};
use crate::{RegionPointLocation as Location, error::rejected};
use crate::algebraic::general::{buffer::Buffer, view::AlgebraicBoundaryPieceView};
use core::{cmp::Ordering, ops::Range};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_intersection::ArcDirection;
use cosmos_memory::{BufferLayout, SharedBuffer};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger};
use table::Table;

/// 开部共边的唯一材料边号，方向以已发布线边的规范走向为准。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WireBoundaryMatch {
    /// 普通区域的边号或代数区域的边界片号。
    pub piece: usize,
    /// 为真时材料在规范线边左侧。
    pub same_direction: bool,
}

/// 规范线边上一个非零闭子段。相邻行可共享端点。
pub struct WireRegionSpan<'a> {
    pub wire_edge: usize,
    /// 线段两端按字典序，真弧逆时针。
    pub curve: AlgebraicBoundaryPieceView<'a>,
    /// 仅描述去掉两端后的开部。
    pub location: Location,
    /// 与 curve 所给端点逐一对应。
    pub endpoints: [Location; 2],
    /// 仅当开部在材料边界上时存在。
    pub boundary: Option<WireBoundaryMatch>,
}

pub struct PublishedWirePartition<'a> {
    wire: &'a PublishedSupport,
    _region: Input<'a>,
    curves: PublishedErosionCurves,
    data: Option<SharedBuffer<u32>>,
}

impl PublishedWirePartition<'_> {
    pub fn len(&self) -> usize { self.curves.len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    fn table(&self) -> Option<Table<'_>> {
        Table::read(self.wire.edge_count(), self.len(), self.data.as_ref()?.as_slice())
    }

    pub fn get(&self, i: usize) -> Option<WireRegionSpan<'_>> {
        let row = self.table()?.row(i)?;
        Some(WireRegionSpan {
            wire_edge: row.wire_edge, curve: self.curves.piece(row.slot)?,
            location: row.location, endpoints: row.endpoints, boundary: row.boundary,
        })
    }

    pub fn edge_range(&self, edge: usize) -> Option<Range<usize>> {
        self.table()?.range(edge)
    }
}

type Pair<'l> = [PreparedResult<'l, u32>; 2];

/// @brief 依规范线边顺序给出所有原子的精确几何、三态及实际重合边。
/// @pre 已检查的普通或代数闭材料和规范一维支撑，空输入合法。
/// @post 每条边的所有行按方向连续覆盖，开部、两端及材料共边分别绑定。
/// @complexity 共同排列以外按原子数、经过数和冻结字长线性计量，数值比较另计。
/// @thread_safety 只读借用两份输入。失败、预算不足或取消时不移交部分表。
pub fn partition_wire_by_region<'a>(
    wire: &'a PublishedSupport, input: Input<'a>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedWirePartition<'a>> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = budget(wire, input, cancel, outer, WORKING_SET_LIMIT)?;
    execute(wire, input, cancel, &ledger, || {})
}

fn budget(
    wire: &PublishedSupport, input: Input<'_>, cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    admit(wire, input, cancel, control(outer)?, limit, 0)
}

fn control(outer: u64) -> Result<u64> {
    let extra = size_of::<(
        [Input<'_>; 8], [PublishedWirePartition<'_>; 3], [Result<Option<Pair<'_>>>; 4],
        [BudgetedScratch<'_, usize>; 5], [BudgetedScratch<'_, [usize; 2]>; 3],
        [BudgetedScratch<'_, Location>; 3], [BudgetedScratch<'_, bool>; 5],
        [Buffer<'_, u32>; 4], [Table<'_>; 4], [table::Record; 3], [Range<usize>; 5],
        [Result<WireRegionSpan<'_>>; 3], [usize; 120], [u32; 36],
    )>() as u64;
    outer.checked_add(extra).ok_or_else(capacity_error)
}

fn execute<'a>(
    wire: &'a PublishedSupport, input: Input<'a>, cancel: CancellationToken<'_>,
    ledger: &ResourceLedger, before_commit: impl FnOnce(),
) -> Result<PublishedWirePartition<'a>> {
    let result = prepare(wire, input, cancel, ledger).and_then(|pending| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let (curves, data) = if let Some(pair) = pending {
            let [geometry, table] = PreparedResult::finish_two_for_return(pair).map_err(|(e, _)| e)?;
            (Some(geometry), Some(table))
        } else {
            ledger.seal()?;
            (None, None)
        };
        Ok(PublishedWirePartition { wire, _region: input, curves: erosion::checked_curves(curves), data })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    wire: &PublishedSupport, input: Input<'_>, cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<Option<Pair<'l>>> {
    if wire.edge_count() == 0 { return Ok(None); }
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let mut g = Geometry::new(ledger, cancel).map_err(construct)?;
    let mixed = arrange(&mut g, wire, input, ledger)?;
    freeze_partition(&mut g, &mixed, input.len(), ledger).map(Some)
}

fn freeze_partition<'l, const N: usize>(
    g: &mut Geometry<'_, '_>, mixed: &Mixed<'_, N>, area: usize, ledger: &'l ResourceLedger,
) -> Result<Pair<'l>> {
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let cancel = g.eval.cancel;
    let (selected, words) = encode::draft(mixed, area, ledger, cancel).map_err(construct)?;
    let data = freeze_words(words, ledger, cancel).map_err(construct)?;
    verify::check(g, mixed, area, selected.as_slice(), data.as_slice(), ledger).map_err(validate)?;
    let curves = erosion::freeze_selected_curves(g, &mixed.a, &mixed.f, selected.as_slice(), ledger)
        .map_err(construct)?.ok_or_else(rejected)?;
    Ok([curves, data])
}

fn freeze_words<'l>(
    words: Buffer<'_, u32>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u32>> {
    let n = words.len();
    let mut buffer = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(n as u64)?)?;
    let mut loan = buffer.loan();
    for chunk in words.as_slice().chunks(256) {
        observe(cancel)?;
        for &word in chunk { loan.append(word)?; }
    }
    drop(words);
    let frozen = buffer.freeze(n).map_err(|(e, _)| e)?;
    frozen.try_prepare_shared().map_err(|(e, _)| e)
}
