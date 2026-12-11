use super::geometry::RegionBoundaryGeometry;
use crate::{ArrangementRegionBoundary, RegionBoundaryWalk, storage::index};
use cosmos_intersection::FragmentIntersectionPoint;
use core::ops::Range;

/// 规范分割的只读借用。点、边、游走和分量编号只在此批内解释。
pub struct CanonicalRegionBoundary<'p, 'r, 'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v> {
    pub(super) boundary: &'r ArrangementRegionBoundary<'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>,
    pub(super) vertices: &'p [u64],
    pub(super) edges: &'p [[u64; 3]],
    pub(super) pieces: &'p [u64],
    pub(super) walks: &'p [u64],
}

/// 规范有向边。两端使用本结果点号，两侧分量沿用原计算边界编号。
/// `pieces` 非空，按边的实际方向排列，提供全部计算子边出现。
pub struct CanonicalRegionBoundaryEdge<'a, 'n, 'd> {
    pub endpoints: [usize; 2],
    pub geometry: RegionBoundaryGeometry<'a, 'n, 'd>,
    pub pieces: Range<usize>,
    pub left_component: usize,
    pub right_component: usize,
}

impl<'r, 'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>
    CanonicalRegionBoundary<'_, 'r, 'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>
{
    pub fn source_boundary(&self) -> &'r ArrangementRegionBoundary<'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v> {
        self.boundary
    }

    pub fn point_count(&self) -> usize { self.vertices.len() }
    pub fn edge_count(&self) -> usize { self.edges.len() }
    pub fn walk_count(&self) -> usize { self.walks.len() }
    pub fn piece_count(&self) -> usize { self.pieces.len() }

    /// 读取对应细分顶点编号，O(1)。
    pub fn source_vertex(&self, point: usize) -> Option<usize> {
        index(*self.vertices.get(point)?).ok()
    }

    /// 读取规范点的原精确位置。越界返回空值，O(1)。
    pub fn point(&self, point: usize) -> Option<FragmentIntersectionPoint<'_, 's, 'a, 'n, 'd>> {
        let skeleton = self.boundary.checked().material().faces().components();
        skeleton.point(self.source_vertex(point)?)
    }

    /// 读取有序映射中的原计算边界边号，可用原边界读视图继续追溯子半边及原子边。O(1)。
    pub fn source_edge(&self, piece: usize) -> Option<usize> {
        index(*self.pieces.get(piece)?).ok()
    }

    /// 从首个有向子边恢复真实载体、圆方向与两侧分量。越界返回空值，O(1)。
    pub fn edge(&self, edge: usize) -> Option<CanonicalRegionBoundaryEdge<'a, 'n, 'd>> {
        let &[a, b, start] = self.edges.get(edge)?;
        let start = index(start).ok()?;
        let end = match self.edges.get(edge + 1) {
            Some(next) => index(next[2]).ok()?,
            None => self.pieces.len(),
        };
        let first = self.boundary.boundary_edge(self.source_edge(start)?)?;
        let skeleton = self.boundary.checked().material().faces().components();
        Some(CanonicalRegionBoundaryEdge {
            endpoints: [index(a).ok()?, index(b).ok()?],
            geometry: RegionBoundaryGeometry::from_half(skeleton, first.half_edge)?,
            pieces: start..end,
            left_component: first.left_component,
            right_component: first.right_component,
        })
    }

    /// 读取原游走对应的连续规范边范围及左侧内部分量，O(1)。
    pub fn walk(&self, walk: usize) -> Option<RegionBoundaryWalk> {
        let start = index(*self.walks.get(walk)?).ok()?;
        let end = match self.walks.get(walk + 1) {
            Some(&next) => index(next).ok()?,
            None => self.edges.len(),
        };
        Some(RegionBoundaryWalk {
            edges: start..end,
            left_component: self.boundary.walk(walk)?.left_component,
        })
    }
}
