//! 按连通查询着色的规范线集。普通分段继续使用单列覆盖。
mod encode;
mod trace;
pub use trace::{PublishedWireSourcePartition, WireSourceSpan, trace_wire_sources};
pub use trace::{PublishedWireSourceOrder, WireSourceVisit, WireVisitBoundary};
pub use trace::{PublishedWireVisitReport, published_wire_visits};
use crate::algebraic::general::boolean::source::intervals;
mod verify;
#[cfg(test)]
mod tests;

use super::*;
use super::super::{Coverage, arrange_with};
use crate::algebraic::general::boolean::{PublishedRegionConnectivity as Index, RegionComponentLocation as Hit};

/// 线边的一段及其三个独立位置。所有编号都属于被借用的连通查询。
pub struct WireComponentSpan<'a> {
    /// 精确曲段、线边号、三态以及共边方向。
    pub span: WireRegionSpan<'a>,
    /// 去掉两端的开部归属。共边时只含这条材料边。
    pub location: Hit<'a>,
    /// 与 span.curve 同向。边界端点含经过该点的全部材料边。
    pub endpoints: [Hit<'a>; 2],
}

pub struct PublishedWireComponentPartition<'a> {
    partition: PublishedWirePartition<'a>,
    _index: &'a Index<'a>,
    words: Option<SharedBuffer<u32>>,
}

impl PublishedWireComponentPartition<'_> {
    pub fn len(&self) -> usize { self.partition.len() }
    pub fn is_empty(&self) -> bool { self.partition.is_empty() }
    pub fn edge_range(&self, edge: usize) -> Option<Range<usize>> { self.partition.edge_range(edge) }

    pub fn get(&self, i: usize) -> Option<WireComponentSpan<'_>> {
        let span = self.partition.get(i)?;
        let slot = self.partition.table()?.row(i)?.slot;
        let words = self.words.as_ref()?.as_slice();
        attach(span, slot, words)
    }
}

fn attach<'a>(span: WireRegionSpan<'a>, slot: usize, words: &'a [u32]) -> Option<WireComponentSpan<'a>> {
    let row = words.get(slot.checked_mul(4)?..)?.get(..4)?;
    let location = match span.location {
        Location::Interior => Hit::Interior {
            interior: row[0].checked_sub(1)? as usize, closed: row[1].checked_sub(1)? as usize,
        },
        Location::Exterior => Hit::Complement { complement: row[1] as usize },
        Location::Boundary => Hit::Boundary { closed: row[0] as usize, pieces: &row[1..2] },
    };
    let endpoint = |r: u32| {
        if r == 0 { return Some(location); }
        let &[n, closed, ref pieces @ ..] = words.get(r as usize..)? else { return None; };
        Some(Hit::Boundary { closed: closed as usize, pieces: pieces.get(..n as usize)? })
    };
    let endpoints = [endpoint(row[2])?, endpoint(row[3])?];
    Some(WireComponentSpan { span, location, endpoints })
}

type Triple<'l> = [PreparedResult<'l, u32>; 3];

/// @brief 给出材料及补集的局部编号。线只有分割作用，不改变材料。
/// @pre 规范线集和已发布的连通查询。空集合法，outer 含调用方控制。
/// @post 每个非零分段及两个端点各有独立归属，边界命中按原号去重升序。
/// @complexity 一次排列与双列绝对锚定，另对实际线面端点命中排序。
/// @thread_safety 同步借用。几何、顺序和分量同账交付，失败或取消无部分结果。
pub fn partition_wire_components<'a>(
    wire: &'a PublishedSupport, index: &'a Index<'a>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedWireComponentPartition<'a>> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = budget(wire, index, cancel, outer, WORKING_SET_LIMIT)?;
    execute(wire, index, cancel, &ledger, || {})
}

fn budget(
    wire: &PublishedSupport, index: &Index<'_>, cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    let extra = size_of::<(
        [&Index<'_>; 12], [Result<Mixed<'_, 2>>; 3], [Coverage<'_, 2>; 3],
        [Result<Option<Triple<'_>>>; 6], [Result<PublishedWireComponentPartition<'_>>; 4],
        [BudgetedScratch<'_, verify::Cursor>; 3], [BudgetedScratch<'_, Option<usize>>; 3],
        [BudgetedScratch<'_, usize>; 8], [BudgetedScratch<'_, u32>; 4],
        [BudgetedScratch<'_, [i64; 2]>; 3], [BudgetedScratch<'_, bool>; 5],
        [Buffer<'_, [usize; 2]>; 3], [Buffer<'_, u32>; 3], [Result<WireComponentSpan<'_>>; 3],
        [crate::RegionPieceComponents; 8], [CancellationToken<'_>; 8], [usize; 112], [u32; 40], [i64; 40],
    )>() as u64;
    let fixed = control(outer)?.checked_add(extra).ok_or_else(capacity_error)?;
    admit(wire, index.source(), cancel, fixed, limit, index.index_bytes()?)
}

fn execute<'a>(
    wire: &'a PublishedSupport, index: &'a Index<'a>, cancel: CancellationToken<'_>,
    ledger: &ResourceLedger, before_commit: impl FnOnce(),
) -> Result<PublishedWireComponentPartition<'a>> {
    let result = prepare(wire, index, cancel, ledger).and_then(|ready| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let [curves, data, words] = if let Some(parts) = ready {
            PreparedResult::finish_three_for_return(parts).map_err(|(e, _)| e)?.map(Some)
        } else {
            ledger.seal()?;
            [None, None, None]
        };
        let partition = PublishedWirePartition {
            wire, _region: index.source(), curves: erosion::checked_curves(curves), data,
        };
        Ok(PublishedWireComponentPartition { partition, _index: index, words })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    wire: &PublishedSupport, index: &Index<'_>, cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<Option<Triple<'l>>> {
    if wire.edge_count() == 0 { return Ok(None); }
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let mut g = Geometry::new(ledger, cancel).map_err(construct)?;
    let m = encode::arrange_indexed(&mut g, wire, index, ledger)?;
    freeze_indexed(&mut g, &m, index, ledger).map(Some)
}

fn freeze_indexed<'l>(
    g: &mut Geometry<'_, '_>, m: &Mixed<'_, 2>, index: &Index<'_>, ledger: &'l ResourceLedger,
) -> Result<Triple<'l>> {
    let cancel = g.eval.cancel;
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let [curves, table] = freeze_partition(g, m, index.piece_count(), ledger)?;
    let count = *curves.as_slice().first().ok_or_else(rejected)? as usize;
    let words = encode::draft(m, index, count, ledger, cancel).map_err(construct)?;
    let labels = freeze_words(words, ledger, cancel).map_err(construct)?;
    verify::check(m, index, count, labels.as_slice(), ledger, cancel).map_err(validate)?;
    Ok([curves, table, labels])
}
