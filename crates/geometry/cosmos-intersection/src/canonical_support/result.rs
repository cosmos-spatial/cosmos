use super::{carrier::CanonicalCarrier, pieces, storage::{CanonicalEdgeSlot, CanonicalPointSlot, SupportPieceSlot}};
use crate::{
    EdgeSources, EventMerge, FragmentIntersectionPoint, PrimitiveFragment,
    event_merge::{carrier::compare_carriers, compare::Comparison},
    overlap_preflight::{invalid, observe},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::quadratic_comparison_capacity;
use core::cmp::Ordering;

/// 库内 DR-6 规范支撑候选。几何身份只由有序闭片段及其精确端点确定。
/// 同批来源仅通过子区间和原子事件读取。所有索引只在各自视图的批次内有效。
pub struct CanonicalSupport<'s, 'a, 'n, 'd> {
    pub(super) events: &'s EventMerge<'s, 's, 'a, 'n, 'd>,
    pub(super) points: &'s [CanonicalPointSlot<'s>],
    pub(super) vertices: &'s [usize],
    pub(super) edges: &'s [CanonicalEdgeSlot],
    pub(super) pieces: &'s [SupportPieceSlot],
    pub(super) point_bits: u64,
}

impl<'s, 'a, 'n, 'd> CanonicalSupport<'s, 'a, 'n, 'd> {
    /// 包括构造交点和圆锚点的比较分量位数许可。
    pub fn component_limit(&self) -> u64 {
        self.point_bits
    }

    pub fn point_count(&self) -> usize {
        self.vertices.len()
    }

    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    /// 按 (x,y) 精确数值字典序排列的必要顶点。
    pub fn point(&self, index: usize) -> Option<FragmentIntersectionPoint<'_, 's, 'a, 'n, 'd>> {
        pieces::point(self.events, self.points, *self.vertices.get(index)?)
    }

    /// 线段按点字典序，圆弧从起点逆时针首次到达终点。越界返回 None。
    pub fn edge(&self, index: usize) -> Option<CanonicalEdgeView<'a, 'n, 'd>> {
        let edge = self.edges.get(index)?;
        Some(CanonicalEdgeView {
            carrier: self.events.source_fragment(edge.carrier)?.into(),
            endpoints: edge.endpoints,
        })
    }

    pub fn events(&self) -> &EventMerge<'s, 's, 'a, 'n, 'd> {
        self.events
    }

    /// 沿该闭片段参考正向逐一读取覆盖来源恒定的子区间；可能存在多余的原子切分。
    pub fn subintervals(&self, edge: usize) -> Option<CanonicalSubintervals<'s, 'a, 'n, 'd>> {
        let edge = self.edges.get(edge)?;
        Some(CanonicalSubintervals {
            events: self.events,
            points: self.points,
            pieces: self.pieces[edge.first_piece..edge.end_piece].iter(),
        })
    }

    /// 依两批分量许可给出跨批几何比较布局。O(1)，尺寸溢出原传。
    pub fn comparison_layout(&self, other: &CanonicalSupport<'_, '_, '_, '_>) -> Result<BufferLayout<u32>> {
        Ok(quadratic_comparison_capacity(self.point_bits.max(other.point_bits))?.amplitude_layout())
    }

    /// @brief 按有序几何闭片段比较 DR-6 无向支撑。
    /// 线段键为字典序两端点，非零线段的两点唯一确定载体；圆弧键为圆及逆时针起终点。
    /// 线段先于圆弧。同值不同来源、划分和载体代表不改变次序；相等当且仅当支持集相等。
    /// @pre 工作区独占且满足 `comparison_layout`，两批单位、坐标系与平面方向相同。
    /// @complexity 时间 O((K+1)L³)，K 为较短边表的长度，L 为比较分量位数。
    /// 算术错误、短区及取消原传。此顺序供库内无向支撑使用。
    pub fn compare_geometry(
        &self,
        other: &CanonicalSupport<'_, '_, '_, '_>,
        workspace: &mut [u32],
        cancel: CancellationToken<'_>,
    ) -> Result<Ordering> {
        observe(cancel)?;
        let capacity = quadratic_comparison_capacity(self.point_bits.max(other.point_bits))?;
        let workspace = workspace.get_mut(..capacity.amplitude_layout().capacity()).ok_or_else(invalid)?;
        let mut cmp = Comparison { workspace, capacity: &capacity, cancel };
        for (l, r) in self.edges.iter().zip(other.edges) {
            observe(cancel)?;
            let order = compare_key_carriers(self.events, l.carrier, other.events, r.carrier, &mut cmp)?;
            if order != Ordering::Equal {
                return Ok(order);
            }
            for (l, r) in l.endpoints.into_iter().zip(r.endpoints) {
                let order = cmp.points(self.point(l).ok_or_else(invalid)?, other.point(r).ok_or_else(invalid)?, None)?;
                if order != Ordering::Equal {
                    return Ok(order);
                }
            }
        }
        observe(cancel)?;
        Ok(self.edges.len().cmp(&other.edges.len()))
    }
}

pub(super) fn compare_key_carriers(
    l: &EventMerge<'_, '_, '_, '_, '_>,
    li: usize,
    r: &EventMerge<'_, '_, '_, '_, '_>,
    ri: usize,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Ordering> {
    let l = l.source_fragment(li).ok_or_else(invalid)?;
    let r = r.source_fragment(ri).ok_or_else(invalid)?;
    if matches!((l, r), (PrimitiveFragment::Segment { .. }, PrimitiveFragment::Segment { .. })) {
        return Ok(Ordering::Equal);
    }
    compare_carriers(l, r, cmp)
}

/// 一条闭支撑几何边。两端编号指向本规范结果的密排必要点。
pub struct CanonicalEdgeView<'a, 'n, 'd> {
    pub carrier: CanonicalCarrier<'a, 'n, 'd>,
    pub endpoints: [usize; 2],
}

/// 规范边中来自单条原子开边的子区间；覆盖迭代器解释子区间的内部。
pub struct CanonicalSubinterval<'s, 'a, 'n, 'd> {
    events: &'s EventMerge<'s, 's, 'a, 'n, 'd>,
    points: &'s [CanonicalPointSlot<'s>],
    piece: SupportPieceSlot,
}

impl<'s, 'a, 'n, 'd> CanonicalSubinterval<'s, 'a, 'n, 'd> {
    /// 两端沿规范边参考方向，可能是仅供来源变化追溯的普通点。
    pub fn endpoints(&self) -> [FragmentIntersectionPoint<'_, 's, 'a, 'n, 'd>; 2] {
        self.piece.endpoints.map(|index| {
            pieces::point(self.events, self.points, index).expect("已形成的子区间关联同批端点")
        })
    }

    pub fn event_edge(&self) -> usize {
        self.piece.atom
    }

    pub fn sources(&self) -> EdgeSources<'_> {
        self.events.edge_sources(self.piece.atom).expect("已形成的子区间关联同批原子边")
    }
}

/// 沿支撑参考正向的子区间迭代器，每次 O(1)。
pub struct CanonicalSubintervals<'s, 'a, 'n, 'd> {
    events: &'s EventMerge<'s, 's, 'a, 'n, 'd>,
    points: &'s [CanonicalPointSlot<'s>],
    pieces: core::slice::Iter<'s, SupportPieceSlot>,
}

impl<'s, 'a, 'n, 'd> Iterator for CanonicalSubintervals<'s, 'a, 'n, 'd> {
    type Item = CanonicalSubinterval<'s, 'a, 'n, 'd>;

    fn next(&mut self) -> Option<Self::Item> {
        Some(CanonicalSubinterval {
            events: self.events,
            points: self.points,
            piece: *self.pieces.next()?,
        })
    }
}
