//! 在来源切口和材料切口共同分段。按区间存几何块，逐行借回原经过。
use super::*;
use cosmos_support_checker::SupportSubinterval;
use intervals::Directory;
mod order;
mod traversal;
mod verify_order;
#[cfg(test)]
mod order_tests;
pub use order::{PublishedWireSourceOrder, WireSourceVisit, WireVisitBoundary};
pub use order::{PublishedWireVisitReport, published_wire_visits};
#[cfg(test)]
mod tests;

/// 一行的几何和材料归属，以及完整覆盖开部的原线子区间。
pub struct WireSourceSpan<'a> {
    /// 线边号属于原 WireSet。材料边号与分量号属于原连通目录。
    pub part: WireComponentSpan<'a>,
    /// 在 part.span.wire_edge 内从零开始编号。
    pub subinterval: usize,
    /// 完整来源子区间。它可以跨多行，sources() 的方向相对于规范线边。
    pub interval: SupportSubinterval<'a>,
}

pub struct PublishedWireSourcePartition<'a> {
    wire: &'a PublishedSupport,
    _index: &'a Index<'a>,
    curves: PublishedErosionCurves,
    tables: Option<[SharedBuffer<u32>; 3]>,
}

impl PublishedWireSourcePartition<'_> {
    pub fn len(&self) -> usize { self.curves.len() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    fn read(&self) -> Option<(Directory<'_>, Table<'_>, &[u32])> {
        read_tables(self.wire.edge_count(), self.len(), self.tables.as_ref()?)
    }

    pub fn edge_range(&self, edge: usize) -> Option<Range<usize>> {
        let (directory, rows, _) = self.read()?;
        let parts = directory.range(edge)?;
        Some(rows.range(parts.start)?.start..rows.range(parts.end.checked_sub(1)?)?.end)
    }

    pub fn subinterval_range(&self, edge: usize, sub: usize) -> Option<Range<usize>> {
        let (directory, rows, _) = self.read()?;
        let parts = directory.range(edge)?;
        let flat = parts.start.checked_add(sub)?;
        if flat >= parts.end { return None; }
        rows.range(flat)
    }

    pub fn get(&self, i: usize) -> Option<WireSourceSpan<'_>> {
        let (directory, rows, labels) = self.read()?;
        let (part, subinterval) = decode_part(&self.curves, directory, &rows, labels, i)?;
        let interval = self.wire.subinterval(part.span.wire_edge, subinterval)?;
        Some(WireSourceSpan { part, subinterval, interval })
    }
}

// 借读和自持路径都只解码已经绑定的行。仅原始来源声明需要向线集借回区间。
fn read_tables(
    edges: usize, count: usize, tables: &[SharedBuffer<u32>; 3],
) -> Option<(Directory<'_>, Table<'_>, &[u32])> {
    let [rows, labels, groups] = tables;
    let directory = Directory::from_count(edges, groups.as_slice())?;
    let table = Table::read(directory.len(), count, rows.as_slice())?;
    Some((directory, table, labels.as_slice()))
}

fn decode_part<'a>(
    curves: &'a PublishedErosionCurves, directory: Directory<'_>, rows: &Table<'_>,
    labels: &'a [u32], i: usize,
) -> Option<(WireComponentSpan<'a>, usize)> {
    let row = rows.row(i)?;
    let (wire_edge, subinterval) = directory.parent(row.wire_edge)?;
    let span = WireRegionSpan {
        wire_edge, curve: curves.piece(row.slot)?, location: row.location,
        endpoints: row.endpoints, boundary: row.boundary,
    };
    Some((attach(span, row.slot, labels)?, subinterval))
}

type Four<'l> = [PreparedResult<'l, u32>; 4];

/// @brief 逐段给出原始经过及分量归属，保留同向和反向重走。
/// @pre 线集是已检查的规范支撑。每个原子区间的来源沿规范方向解释。
/// @post 一个区间可分多段。每行开部恰由其原区间的整个来源表覆盖。
/// @complexity 单次排列按实际子区间、单调片、闭盒相遇和数值位长计，另有线性目录。
/// @thread_safety 同步只读借用。失败与取消均不交付部分结果。
pub fn trace_wire_sources<'a>(
    wire: &'a PublishedSupport, index: &'a Index<'a>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedWireSourcePartition<'a>> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = budget(wire, index, cancel, outer, WORKING_SET_LIMIT)?;
    execute(wire, index, cancel, &ledger, || {})
}

fn budget(
    wire: &PublishedSupport, index: &Index<'_>, cancel: CancellationToken<'_>, outer: u64, limit: u64,
) -> Result<ResourceLedger> {
    let extra = size_of::<(
        [Result<PublishedWireSourcePartition<'_>>; 4], [Result<Option<Four<'_>>>; 6],
        [Directory<'_>; 12], [Buffer<'_, u32>; 3], [Result<WireSourceSpan<'_>>; 2],
        [cosmos_intersection::FragmentInputLimbs<'_>; 4], [cosmos_support_checker::SupportEdge<'_>; 3],
        [SupportSubinterval<'_>; 5], [CancellationToken<'_>; 5], [usize; 64], [u32; 24],
    )>() as u64;
    super::budget(wire, index, cancel, outer.checked_add(extra).ok_or_else(capacity_error)?, limit)
}

fn execute<'a>(
    wire: &'a PublishedSupport, index: &'a Index<'a>, cancel: CancellationToken<'_>,
    ledger: &ResourceLedger, before_commit: impl FnOnce(),
) -> Result<PublishedWireSourcePartition<'a>> {
    let result = prepare(wire, index, cancel, ledger).and_then(|pending| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let (curves, tables) = if let Some(four) = pending {
            let [curves, rows, labels, groups] =
                PreparedResult::finish_four_for_return(four).map_err(|(e, _)| e)?;
            (Some(curves), Some([rows, labels, groups]))
        } else {
            ledger.seal()?;
            (None, None)
        };
        Ok(PublishedWireSourcePartition { wire, _index: index, curves: erosion::checked_curves(curves), tables })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    wire: &PublishedSupport, index: &Index<'_>, cancel: CancellationToken<'_>, ledger: &'l ResourceLedger,
) -> Result<Option<Four<'l>>> {
    if wire.edge_count() == 0 { return Ok(None); }
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let raw = intervals::draft(wire, ledger, cancel).map_err(construct)?;
    let groups = freeze_words(raw, ledger, cancel).map_err(construct)?;
    let directory = intervals::check(wire, groups.as_slice(), cancel).map_err(validate)?;
    let mut g = Geometry::new(ledger, cancel).map_err(construct)?;
    let m = encode::arrange_by(&mut g, wire, index, ledger, Some(directory))?;
    let [curves, rows, labels] = freeze_indexed(&mut g, &m, index, ledger)?;
    Ok(Some([curves, rows, labels, groups]))
}
