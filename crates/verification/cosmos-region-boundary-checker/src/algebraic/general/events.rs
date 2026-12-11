//! 真正闭片对的输出敏感候选与共同顶点归并。
mod pairs;
mod spatial;
mod atoms;

pub(super) use atoms::{Atom, Arrangement};
pub(super) use atoms::reverse;
pub(super) use atoms::carrier_order;
pub(super) use pairs::{contains, intersect_fragments};
pub(super) use spatial::{visit_closed_bounds,bounds};

use super::{buffer::Buffer, generate::Fragments, geometry::{Geometry, Point}};
use crate::error::{observe, rejected};
use cosmos_foundation::Result;
use cosmos_intersection::try_sort;
use cosmos_runtime::ResourceLedger;
use core::cmp::Ordering;

#[derive(Clone, Copy)]
struct Cut {
    piece: usize,
    point: Point,
    vertex: usize,
}

impl<'l> Arrangement<'l> {
    pub(super) fn construct(
        geometry: &mut Geometry<'l, '_>, fragments: &Fragments<'l>, ledger: &'l ResourceLedger,
    ) -> Result<Self> {
        Self::construct_with_split(geometry, fragments, None, ledger)
    }

    /// @brief 对两份已发布材料的单调片构造共同排列。
    /// @pre 调用方已用两份实际发布值核验全部片及左右分隔 `split`。
    /// @post 保留全部原片端点、跨侧精确事件、整圆锚点所需辅助切点。
    /// @complexity N 为单调片数，K 为闭盒相遇数。仍枚举 K 对，只对跨侧求精确交点。
    pub(super) fn construct_published(
        geometry: &mut Geometry<'l, '_>, fragments: &Fragments<'l>, split: usize, ledger: &'l ResourceLedger,
    ) -> Result<Self> {
        Self::construct_with_split(geometry, fragments, Some(split), ledger)
    }

    fn construct_with_split(
        geometry: &mut Geometry<'l, '_>, fragments: &Fragments<'l>, split: Option<usize>, ledger: &'l ResourceLedger,
    ) -> Result<Self> {
        let cancel = geometry.eval.cancel;
        let mut cuts = Buffer::new(ledger, 0)?;
        for (piece, fragment) in fragments.pieces.as_slice().iter().enumerate() {
            observe(cancel)?;
            for point in fragment.endpoints {
                cuts.push(Cut { piece, point, vertex: 0 }, cancel)?;
            }
        }
        spatial::visit_boxes(geometry, fragments, ledger, |g, a, b| {
            // 已发布同侧规范边只在真端点相遇。原边的单调子片也已登记共同切点。
            if split.is_some_and(|split| (a < split) == (b < split)) { return Ok(()); }
            let entries = pairs::intersect(g, fragments, a, b)?;
            for (piece, point) in entries.into_iter().flatten() {
                cuts.push(Cut { piece, point, vertex: 0 }, cancel)?;
            }
            Ok(())
        })?;
        try_sort(cuts.as_mut_slice(), |a,b| geometry.cmp_point(a.point,b.point))?;
        let mut vertices = Buffer::new(ledger, 0)?;
        for cut in cuts.as_mut_slice() {
            observe(cancel)?;
            let different = match vertices.as_slice().last().copied() {
                Some(previous) => geometry.cmp_point(previous, cut.point)? != Ordering::Equal,
                None => true,
            };
            if different { vertices.push(cut.point, cancel)?; }
            cut.vertex = vertices.len().checked_sub(1).ok_or_else(rejected)?;
        }
        try_sort(cuts.as_mut_slice(), |a,b| {
            observe(cancel)?;
            Ok((a.piece,a.vertex).cmp(&(b.piece,b.vertex)))
        })?;
        let (atoms,occurrences) = atoms::extract(geometry, fragments, cuts.as_slice(), ledger)?;
        Ok(Self { vertices, atoms,occurrences })
    }
}
