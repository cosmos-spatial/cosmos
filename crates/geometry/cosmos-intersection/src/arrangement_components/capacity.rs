use super::storage::{ArrangementAnchorSlot, ArrangementComponent, ArrangementSubedgeSlot};
use crate::ArrangementRotation;
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{NaturalCapacity, QuadraticComparisonCapacity, quadratic_comparison_capacity};
use core::alloc::Layout;

/// 极值细分、连通分量及周期派生的独占预备容量。所有槽由调用方提供。
pub struct ArrangementComponentsCapacity {
    anchors: usize,
    edges: usize,
    atom_offsets: usize,
    halves: usize,
    vertices: usize,
    amplitudes: BufferLayout<u32>,
    pub(super) anchor_words: usize,
    pub(super) comparison: QuadraticComparisonCapacity,
}

impl ArrangementComponentsCapacity {
    pub fn anchor_slots(&self) -> usize { self.anchors }
    pub fn edge_slots(&self) -> usize { self.edges }
    pub fn atom_offset_slots(&self) -> usize { self.atom_offsets }

    /// 左右后继、半边的左周期及周期代表各使用这么多索引槽。
    pub fn half_edge_slots(&self) -> usize { self.halves }

    /// 顶点所属分量、分量及遍历队列各使用这么多槽。
    pub fn vertex_slots(&self) -> usize { self.vertices }

    pub fn anchor_amplitudes_layout(&self) -> BufferLayout<u32> { self.amplitudes }
    pub fn workspace_layout(&self) -> BufferLayout<u32> { self.comparison.amplitude_layout() }

    /// 同批已检细分点与原载体的精确比较许可，含构造的左右极值。O(1)。
    pub fn comparison_capacity(&self) -> &QuadraticComparisonCapacity { &self.comparison }
}

impl ArrangementRotation<'_, '_, '_, '_> {
    /// @brief 预检当前嵌入的细分与分量存储。O(1)，尺寸或位长溢出返回容量错误。
    /// C 个不同圆载体最多新增 2C 个极值，每个新点只切开一条原子弧，因为开边不重合。
    /// V 个原顶点、E 条原子边，所需顶点和子边分别不超过 V+2C 和 E+2C。
    pub fn arrangement_components_capacity(&self) -> Result<ArrangementComponentsCapacity> {
        let anchors = self.complete.circles.checked_mul(2).ok_or_else(overflow)?;
        let atoms = self.events().edge_count();
        let edges = atoms.checked_add(anchors).ok_or_else(overflow)?;
        let atom_offsets = atoms.checked_add(1).ok_or_else(overflow)?;
        let halves = edges.checked_mul(2).ok_or_else(overflow)?;
        let vertices = self.events().point_count().checked_add(anchors).ok_or_else(overflow)?;
        check_layout::<ArrangementAnchorSlot<'static>>(anchors)?;
        check_layout::<ArrangementSubedgeSlot>(edges)?;
        check_layout::<usize>(atom_offsets)?;
        check_layout::<usize>(halves)?;
        check_layout::<usize>(vertices)?;
        check_layout::<ArrangementComponent>(vertices)?;

        let carrier_bits = self.complete.carrier_bits;
        // 有理平方的退化分支计算 h±√ρ，一次有理加减的分量位长至多 2H+1。
        let anchor_bits = if anchors == 0 { 0 } else {
            carrier_bits.checked_mul(2).and_then(|n| n.checked_add(1)).ok_or_else(overflow)?
        };
        let anchor_words = if anchor_bits == 0 { 0 } else {
            NaturalCapacity::for_max_bits(anchor_bits)?.limb_capacity()
        };
        let words = anchors.checked_mul(8).and_then(|n| n.checked_mul(anchor_words)).ok_or_else(overflow)?;
        let amplitudes = BufferLayout::for_capacity(u64::try_from(words).map_err(|_| overflow())?)?;
        // 原顶点位宽由同一环序结果携带。另计原载体许可和此步可能生成的新极值。
        let comparison = quadratic_comparison_capacity(self.geometry_bits.max(carrier_bits).max(anchor_bits))?;
        Ok(ArrangementComponentsCapacity { anchors, edges, atom_offsets, halves, vertices, amplitudes, anchor_words, comparison })
    }
}

fn check_layout<T>(count: usize) -> Result<()> {
    Layout::array::<T>(count).map_err(|_| overflow())?;
    Ok(())
}

fn overflow() -> Error {
    Error::new(ErrorCode::RepresentationCapacityExceeded)
}
