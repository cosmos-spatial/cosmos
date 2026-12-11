use crate::{RegionComponentKind, storage::index};
use cosmos_support_checker::CheckedArrangementRegion;
use core::ops::Range;

/// 从已检输入派生的本批计算边界。游走与分量编号仅在本次结果内解释。
pub struct ArrangementRegionBoundary<'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v> {
    pub(crate) checked: &'c CheckedArrangementRegion<'s, 'm, 'f, 'a, 'n, 'd, 'v>,
    pub(crate) face_components: &'o [u64],
    pub(crate) edges: &'o [u64],
    pub(crate) starts: &'o [u64],
    pub(crate) interior_end: usize,
    pub(crate) component_count: usize,
}

/// 一次边界边出现。端点和半边均使用已检细分骨架编号。
/// 通过对应半边可读取精确端点、解析载体区间及方向。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RegionBoundaryEdge {
    pub half_edge: usize,
    pub endpoints: [usize; 2],
    pub left_component: usize,
    pub right_component: usize,
}

/// 一条闭合游走的有序边范围及贯穿整个游走的左侧内部分量。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegionBoundaryWalk {
    pub edges: Range<usize>,
    pub left_component: usize,
}

impl<'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>
    ArrangementRegionBoundary<'o, 'c, 's, 'm, 'f, 'a, 'n, 'd, 'v>
{
    pub fn checked(&self) -> &'c CheckedArrangementRegion<'s, 'm, 'f, 'a, 'n, 'd, 'v> {
        self.checked
    }

    pub fn boundary_edge_count(&self) -> usize {
        self.edges.len()
    }

    pub fn walk_count(&self) -> usize {
        self.starts.len()
    }

    pub fn exterior_component(&self) -> usize {
        0
    }

    pub fn interior_components(&self) -> Range<usize> {
        1..self.interior_end
    }

    pub fn holes(&self) -> Range<usize> {
        self.interior_end..self.component_count
    }

    pub fn component_kind(&self, component: usize) -> Option<RegionComponentKind> {
        if component == self.exterior_component() {
            Some(RegionComponentKind::Exterior)
        } else if self.interior_components().contains(&component) {
            Some(RegionComponentKind::Interior)
        } else if self.holes().contains(&component) {
            Some(RegionComponentKind::Hole)
        } else {
            None
        }
    }

    /// 依据当前已检真面编号访问同一开集分量。越界返回空值，O(1)。
    pub fn face_component(&self, face: usize) -> Option<usize> {
        index(*self.face_components.get(face)?).ok()
    }

    /// 以游走内顺序访问边，边的左右归属由同批真面映射取得，O(1)。
    pub fn boundary_edge(&self, edge: usize) -> Option<RegionBoundaryEdge> {
        let half_edge = index(*self.edges.get(edge)?).ok()?;
        let faces = self.checked.material().faces();
        let [left, right] = faces.half_edge_faces(half_edge)?;
        Some(RegionBoundaryEdge {
            half_edge,
            endpoints: faces.components().half_edge(half_edge)?.endpoints,
            left_component: self.face_component(left)?,
            right_component: self.face_component(right)?,
        })
    }

    /// 按游走编号读取连续、非空的边范围及其左侧归属，O(1)。
    pub fn walk(&self, walk: usize) -> Option<RegionBoundaryWalk> {
        let start = index(*self.starts.get(walk)?).ok()?;
        let end = match self.starts.get(walk + 1) {
            Some(&next) => index(next).ok()?,
            None => self.edges.len(),
        };
        Some(RegionBoundaryWalk {
            edges: start..end,
            left_component: self.boundary_edge(start)?.left_component,
        })
    }
}
