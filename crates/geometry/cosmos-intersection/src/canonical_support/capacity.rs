use super::storage::{CanonicalEdgeSlot, CanonicalPointSlot, SupportPieceSlot};
use crate::CompleteEventMerge;
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{NaturalCapacity, QuadraticComparisonCapacity, quadratic_comparison_capacity};
use core::alloc::Layout;

/// 同批实际顶点、原子边及不同圆载体数的受检预备容量。
pub struct CanonicalSupportCapacity {
    points: usize,
    atoms: usize,
    pieces: usize,
    pub(super) compare: QuadraticComparisonCapacity,
    pub(super) anchor_words: usize,
    anchors: BufferLayout<u32>,
}

impl CanonicalSupportCapacity {
    pub fn point_slots(&self) -> usize {
        self.points
    }

    pub fn vertex_order_slots(&self) -> usize {
        self.points
    }

    pub fn edge_slots(&self) -> usize {
        self.pieces
    }

    pub fn piece_slots(&self) -> usize {
        self.pieces
    }

    pub fn atom_order_slots(&self) -> usize {
        self.atoms
    }

    /// 规范构造或同等级比较所需的一块独占工作区。
    pub fn workspace_layout(&self) -> BufferLayout<u32> {
        self.compare.amplitude_layout()
    }

    /// 锚点独立输出幅值；纯线批次为零。
    pub fn anchor_amplitudes_layout(&self) -> BufferLayout<u32> {
        self.anchors
    }
}

impl CompleteEventMerge<'_, '_, '_, '_, '_> {
    /// @brief 按 V 个真实事件点、E 条原子边、C 个不同圆载体预检槽布局。
    /// 点和顶点索引各至多 V+2C，边与来源子区间各至多 E+2C。
    /// 纯线批次不需要任何锚点幅值；外层仍计量实际同时存活的描述、输入及对齐。
    /// O(1)，计数、位长或字节溢出返回 RepresentationCapacityExceeded，无申请。
    pub fn canonical_support_capacity(&self) -> Result<CanonicalSupportCapacity> {
        let count = self.circles.checked_mul(2).ok_or_else(overflow)?;
        let atoms = self.events().edge_count();
        let points = self.events().point_count().checked_add(count).ok_or_else(overflow)?;
        let pieces = atoms.checked_add(count).ok_or_else(overflow)?;
        check_layout::<CanonicalPointSlot<'static>>(points)?;
        check_layout::<usize>(points)?;
        check_layout::<usize>(atoms)?;
        check_layout::<CanonicalEdgeSlot>(pieces)?;
        check_layout::<SupportPieceSlot>(pieces)?;

        // h±√ρ 的有理退化遵守一次加减的 2H+1 位许可，非平方只拷贝输入分量。
        let anchor_bits = self.carrier_bits.checked_mul(2)
            .and_then(|bits| bits.checked_add(1)).ok_or_else(overflow)?;
        let anchor_words = NaturalCapacity::for_max_bits(anchor_bits)?.limb_capacity();
        let words = count.checked_mul(8)
            .and_then(|parts| parts.checked_mul(anchor_words)).ok_or_else(overflow)?;
        let anchors = BufferLayout::for_capacity(u64::try_from(words).map_err(|_| overflow())?)?;
        let compare = quadratic_comparison_capacity(self.point_bits.max(anchor_bits))?;
        Ok(CanonicalSupportCapacity { points, atoms, pieces, compare, anchor_words, anchors })
    }
}

fn check_layout<T>(count: usize) -> Result<()> {
    Layout::array::<T>(count).map_err(|_| overflow())?;
    Ok(())
}

pub(super) fn overflow() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}
