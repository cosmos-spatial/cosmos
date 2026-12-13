//! 单次构造并接手已核行程，所有几何和编号的解释均不再依赖原输入。
use super::*;
mod contours;
use crate::algebraic::general::boolean::{
    RegionPieceComponents, connectivity::piece_at, published_region_connectivity,
};

/// 各表只在本模块同时取得，不从外部接收行号、来源目录或材料目录。
pub struct PublishedWireVisitReport {
    sources: usize,
    contours: usize,
    edges: usize,
    pieces: usize,
    counts: [usize; 3],
    index: Option<SharedBuffer<u32>>,
    curves: PublishedErosionCurves,
    tables: Option<[SharedBuffer<u32>; 3]>,
    words: Option<SharedBuffer<u64>>,
}

impl PublishedWireVisitReport {
    pub fn source_count(&self) -> usize { self.sources }
    pub fn wire_edge_count(&self) -> usize { self.edges }
    pub fn row_count(&self) -> usize { self.curves.len() }
    pub fn len(&self) -> usize { visits::len(self.sources, &self.words) }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn piece_count(&self) -> usize { self.pieces }
    pub fn interior_count(&self) -> usize { self.counts[0] }
    pub fn hole_count(&self) -> usize { self.counts[1] }
    pub fn closed_count(&self) -> usize { self.counts[2] }

    /// 只在本报告中解释材料片号。O(1) 取两侧归属。
    pub fn piece(&self, i: usize) -> Option<RegionPieceComponents> { piece_at(&self.index, i) }

    /// O(1) 取单个展平来源的全部经过，范围内行序沿该来源走向。
    pub fn source_range(&self, id: usize) -> Option<Range<usize>> {
        visits::source_range(self.sources, &self.words, id)
    }

    /// O(log(J+1)) 查询，不复制几何或命中列。J 为来源声明数。
    pub fn get(&self, i: usize) -> Option<WireSourceVisit<'_>> {
        visits::get(self.sources, self.edges, &self.curves, &self.tables, &self.words, self.contours, i)
    }

    /// 本次新建的至多六份缓冲由该报告独占，含各自的共享控制，不含已入槽的报告本体。
    pub fn allocation_bytes(&self) -> Result<u64> {
        let curves = self.curves.borrowed_bytes()?.checked_sub(size_of_val(&self.curves) as u64)
            .ok_or_else(capacity_error)?;
        let mut total = curves
            .checked_add(self.index.as_ref().map_or(0, SharedBuffer::allocation_bytes))
            .and_then(|n| n.checked_add(self.words.as_ref().map_or(0, SharedBuffer::allocation_bytes)))
            .ok_or_else(capacity_error)?;
        if let Some(tables) = &self.tables {
            for words in tables {
                total = total.checked_add(words.allocation_bytes()).ok_or_else(capacity_error)?;
            }
        }
        Ok(total)
    }
}

/// @brief 把同次连通目录、线面来源分段和经过次序作为一份自持报告交付。
/// @pre 同系已发布输入。outer 已扣除线集、材料和本次取消状态。空输入合法。
/// @post 反向或重走按原次序展开，标量和端点命中列仍借自报告，不复制几何。
/// @complexity 一次材料连通和一次线面排列，随候选、事件、实际命中与精确位长计费。
/// 另对 J 条声明作 O(J log(J+1)) 排序及线性核验，S 个来源按 C 条轮廓作 O(S log(C+1))
/// 的原始邻接核对。目录不随逻辑经过数展开。
/// @thread_safety 同步只读。三阶段独占账目，移交时不分配，失败或取消不交付部分报告。
pub fn published_wire_visits(
    wire: &PublishedSupport, input: Input<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<PublishedWireVisitReport> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let control = size_of::<(
        [&PublishedSupport; 4], [Input<'_>; 4], [CancellationToken<'_>; 4],
        [Result<Index<'_>>; 3], [Result<PublishedWireSourcePartition<'_>>; 3],
        [Result<PublishedWireSourceOrder<'_>>; 3], [Result<PublishedWireVisitReport>; 4],
        [Option<SharedBuffer<u64>>; 3], [usize; 24],
    )>() as u64;
    let fixed = outer.checked_add(control).ok_or_else(capacity_error)?;
    // 材料连通阶段不会借入线，原支撑仍驻留。后续入口自行重计实际借用和前序表。
    let first = fixed.checked_add(wire.borrowed_bytes()?).ok_or_else(capacity_error)?;
    let index = published_region_connectivity(input, cancel, first)?;
    let trace = trace_wire_sources(wire, &index, cancel, fixed)?;
    let extra = size_of::<(
        [Option<cosmos_support_checker::PublishedSource>; 6], [Range<usize>; 8],
        [Result<Option<SharedBuffer<u64>>>; 4], [usize; 32], [&[u64]; 6],
    )>() as u64;
    let order_control = fixed.checked_add(extra).ok_or_else(capacity_error)?;
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = budget(&trace, cancel, order_control, WORKING_SET_LIMIT)?;
    let words = freeze(&trace, cancel, &ledger, true, || {})?;
    let PublishedWireSourcePartition { curves, tables, .. } = trace;
    let report = PublishedWireVisitReport {
        sources: wire.source_count(), contours: wire.contour_count(),
        edges: wire.edge_count(), pieces: index.piece_count(),
        counts: [index.interior_count(), index.hole_count(), index.closed_count()],
        index: index.into_piece_table(), curves, tables, words,
    };
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(report)
}
