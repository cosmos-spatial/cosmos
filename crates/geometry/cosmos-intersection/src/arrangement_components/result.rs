use super::{storage::ArrangementComponent, subdivision::Subdivision};
use crate::{ArrangementRotation, BoundaryCycle, FragmentIntersectionPoint, SourceDirection};
use core::ops::Range;

/// 同一完整嵌入批的计算细分、骨架连通分量及全部排列周期。
/// 编号在本视图内解释。顶点沿用原事件点前缀，附加的极值不参与公共几何身份。
pub struct ArrangementComponents<'s, 'a, 'n, 'd> {
    pub(super) subdivision: Subdivision<'s, 'a, 'n, 'd>,
    pub(super) left_next: &'s [usize],
    pub(super) right_next: &'s [usize],
    pub(super) left_cycles: &'s [usize],
    pub(super) cycle_starts: &'s [usize],
    pub(super) vertex_components: &'s [usize],
    pub(super) components: &'s [ArrangementComponent],
}

impl<'s, 'a, 'n, 'd> ArrangementComponents<'s, 'a, 'n, 'd> {
    pub fn rotation(&self) -> &'s ArrangementRotation<'s, 'a, 'n, 'd> { self.subdivision.rotation }
    pub fn vertex_count(&self) -> usize { self.vertex_components.len() }
    pub fn half_edge_count(&self) -> usize { self.left_next.len() }

    /// 返回原事件点或精确构造的左右极值，O(1)。
    pub fn point(&self, vertex: usize) -> Option<FragmentIntersectionPoint<'_, 's, 'a, 'n, 'd>> {
        self.subdivision.point(vertex)
    }

    /// 返回逆时针出边环。建立迭代器及读取每项均为 O(1)。
    pub fn outgoing(&self, vertex: usize) -> Option<impl Iterator<Item = usize> + '_> {
        self.subdivision.outgoing(vertex)
    }

    /// 沿原子边参考方向所经过的子边范围。子边 k 的两个半边为 2k 和 2k+1。
    pub fn subedges(&self, atom: usize) -> Option<Range<usize>> {
        self.subdivision.subedges(atom)
    }

    /// 有向区间与两侧后继、周期。顶点及半边编号属于细分，原子边属于原事件批。
    pub fn half_edge(&self, half: usize) -> Option<RefinedHalfEdgeView> {
        let &left_next = self.left_next.get(half)?;
        let edge = self.subdivision.edges.get(half / 2)?;
        let twin = half ^ 1;
        let mut endpoints = edge.endpoints;
        let direction = if half % 2 == 0 {
            SourceDirection::Forward
        } else {
            endpoints.swap(0, 1);
            SourceDirection::Reverse
        };
        Some(RefinedHalfEdgeView {
            endpoints, atom: edge.atom, direction, twin, left_next, right_next: *self.right_next.get(half)?,
            left_cycle: *self.left_cycles.get(half)?, right_cycle: *self.left_cycles.get(twin)?,
        })
    }

    /// 读取原轮廓经过及其相对子半边的方向。建立及单次读取均为 O(1)。
    pub fn sources(&self, half: usize) -> Option<impl Iterator<Item = (usize, SourceDirection)> + 's> {
        self.left_next.get(half)?;
        let atom = self.subdivision.edges[half / 2].atom;
        self.rotation().sources(2 * atom + half % 2)
    }

    pub fn component_of_vertex(&self, vertex: usize) -> Option<usize> {
        self.vertex_components.get(vertex).copied()
    }

    /// 下标为分量编号。外部周期只相对于所属分量，嵌套的分量可以各有自身外部。
    pub fn components(&self) -> &'s [ArrangementComponent] { self.components }

    pub fn cycle_count(&self) -> usize { self.cycle_starts.len() }

    /// 由周期编号遍历完整左侧轨道，每条半边 O(1)。桥的两侧可能落入同一周期。
    pub fn boundary_cycle(&self, cycle: usize) -> Option<BoundaryCycle<'s>> {
        BoundaryCycle::new(self.left_next, *self.cycle_starts.get(cycle)?)
    }
}

/// 细分后的一条有向子边。左右后继都从本半边的终点出发。
pub struct RefinedHalfEdgeView {
    pub endpoints: [usize; 2],
    pub atom: usize,
    pub direction: SourceDirection,
    pub twin: usize,
    pub left_next: usize,
    pub right_next: usize,
    pub left_cycle: usize,
    pub right_cycle: usize,
}
