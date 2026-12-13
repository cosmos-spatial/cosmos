use super::{PublishedAlgebraicRegion, SharedBuffer, erosion::PublishedErosionPoints};
use crate::algebraic::{AlgebraicBoundaryPieceView as View, AlgebraicScalarView};
use core::ops::Range;

/// 共同几何记录只负责规范片、切号及行定位。行内字段由各自的具名结果解释。
pub(in crate::algebraic::general) struct Storage {
    pub(in crate::algebraic::general) region: PublishedAlgebraicRegion,
    pub(in crate::algebraic::general) index: Option<SharedBuffer<u32>>,
    pub(in crate::algebraic::general) knots: PublishedErosionPoints,
}

impl Storage {
    /// 圆端材料与有序混合链的边界追溯共用相同的物理布局。按区域、目录和切点顺序返回实际存储及其控制。
    /// 仅在当前所有者存活期间有效，空项保留空范围。O(1) 只读，不分配。
    pub(in crate::algebraic::general) fn borrowed_allocation_ranges(
        &self,
    ) -> cosmos_foundation::Result<[[usize; 2]; 8]> {
        let [a, b, c, d] = self.region.borrowed_allocation_ranges()?;
        let [e, f] = match &self.index {
            Some(index) => index.borrowed_allocation_ranges()?,
            None => [[0; 2]; 2],
        };
        let [g, h] = self.knots.borrowed_allocation_ranges()?;
        Ok([a, b, c, d, e, f, g, h])
    }

    /// O(1) 定位当前规范片的全部子片。
    pub(in crate::algebraic::general) fn span_count(&self, piece: usize) -> Option<usize> {
        Some(Table::read(self.index.as_ref()?.as_slice())?.range(piece)?.len())
    }

    /// 只读借用，无分配。两个编号分别受规范片和片内子片数约束。
    pub(in crate::algebraic::general) fn span_data(&self, piece: usize, index: usize) -> Option<(View<'_>,&[u32])> {
        let t = Table::read(self.index.as_ref()?.as_slice())?;
        let range = t.range(piece)?;
        if index >= range.len() { return None; }
        let row = range.start + index;
        let mut geometry = self.region.piece_view(piece)?;
        let ends = match &mut geometry {
            View::Segment(s) => &mut s.endpoints,
            View::Arc(a) => &mut a.endpoints,
            View::Compact(_) => return None,
        };
        if row != range.start { ends[0] = self.knot(t.ends[row-1])?; }
        if row+1 != range.end { ends[1] = self.knot(t.ends[row])?; }
        Some((geometry,t.sources(row)?))
    }

    fn knot(&self, id: u32) -> Option<[AlgebraicScalarView<'_>;2]> {
        self.knots.point(id as usize)
    }
}

/// 前两字为规范片数、子片数。随后是两级范围和子片末端切号。片尾只设标记，
/// 直接复用规范片真实终点。末个范围的尾偏移同时限定整份原号表。
pub(in crate::algebraic::general) struct Table<'a> {
    pub(in crate::algebraic::general) pieces: &'a [u32],
    pub(in crate::algebraic::general) ends: &'a [u32],
    pub(in crate::algebraic::general) offsets: &'a [u32],
    pub(in crate::algebraic::general) labels: &'a [u32],
}

impl<'a> Table<'a> {
    pub(in crate::algebraic::general) fn read(words: &'a [u32]) -> Option<Self> {
        let [m,n,rest @ ..] = words else { return None; };
        let (pieces,rest) = rest.split_at_checked((*m as usize).checked_add(1)?)?;
        let (ends,rest) = rest.split_at_checked(*n as usize)?;
        let (offsets,labels) = rest.split_at_checked((*n as usize).checked_add(1)?)?;
        Some(Self { pieces, ends, offsets, labels })
    }

    pub(in crate::algebraic::general) fn range(&self, piece: usize) -> Option<Range<usize>> {
        let begin = *self.pieces.get(piece)? as usize;
        let end = *self.pieces.get(piece+1)? as usize;
        (begin < end && end <= self.ends.len()).then_some(begin..end)
    }

    pub(in crate::algebraic::general) fn sources(&self, row: usize) -> Option<&'a [u32]> {
        let begin = *self.offsets.get(row)? as usize;
        let end = *self.offsets.get(row+1)? as usize;
        self.labels.get(begin..end)
    }
}
