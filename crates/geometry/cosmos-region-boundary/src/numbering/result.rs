use super::map::NumberingMap;
use crate::{
    CanonicalRegionBoundaryEdgeKey, RegionBoundaryComponentKeys, RegionBoundaryGeometry,
    RegionComponentKind, storage::index,
};
use cosmos_intersection::FragmentIntersectionPoint;

/// 绑定实际分量键与封存置换的规范编号视图。编号在相同坐标系、单位和规则下
/// 对等价规范分割一致。全部常规读取为 O(1)，越界返回 `None`。
pub struct RegionBoundaryNumbering<'s, 'o> {
    pub(super) keys: &'s RegionBoundaryComponentKeys<'s, 's>,
    pub(super) points: NumberingMap<'o>,
    pub(super) edges: NumberingMap<'o>,
    pub(super) walks: NumberingMap<'o>,
    pub(super) components: NumberingMap<'o>,
    // 按源规范边号访问其唯一源游走号。游走内相邻源边的顺序保持真实后继。
    pub(super) edge_walks: &'o [u64],
}

/// 按稳定编号读取的有向边。端点按真实方向排列，后继在同一游走内闭合。
/// 内切处相邻边可能有不同的右侧分量。
pub struct StableRegionBoundaryEdge<'s> {
    pub geometry: RegionBoundaryGeometry<'s, 's, 's>,
    pub endpoints: [usize; 2],
    pub walk: usize,
    pub successor: usize,
    pub left_component: usize,
    pub right_component: usize,
}

/// 规范游走的边数与左侧稳定分量号。边位置由 `walk_edge` 按规范起点解释。
pub struct StableRegionBoundaryWalk {
    pub edge_count: usize,
    pub left_component: usize,
}

/// 分量的种类与成员数。`component_member` 按种类返回稳定游走号或稳定边号。
pub struct StableRegionBoundaryComponent {
    pub kind: RegionComponentKind,
    pub member_count: usize,
}

impl<'s> RegionBoundaryNumbering<'s, '_> {
    /// 原分量键、规范分割、计算子边及原子边的追溯入口。
    /// 使用 `source_*` 映射取得绑定批次的局部编号后解读源记录。
    pub fn source_component_keys(&self) -> &'s RegionBoundaryComponentKeys<'s, 's> {
        self.keys
    }

    pub fn point_count(&self) -> usize { self.points.count() }
    pub fn edge_count(&self) -> usize { self.edges.count() }
    pub fn walk_count(&self) -> usize { self.walks.count() }
    pub fn component_count(&self) -> usize { self.components.count() }

    /// 从稳定点号返回同批的源规范点号。
    pub fn source_point(&self, stable: usize) -> Option<usize> { self.points.source(stable) }
    /// 从同批源规范点号返回稳定点号。
    pub fn stable_point(&self, source: usize) -> Option<usize> { self.points.stable(source) }
    /// 从稳定边号返回同批的源规范边号。
    pub fn source_edge(&self, stable: usize) -> Option<usize> { self.edges.source(stable) }
    /// 从同批源规范边号返回稳定边号。
    pub fn stable_edge(&self, source: usize) -> Option<usize> { self.edges.stable(source) }
    /// 从稳定游走号返回同批的源游走号。
    pub fn source_walk(&self, stable: usize) -> Option<usize> { self.walks.source(stable) }
    /// 从同批源游走号返回稳定游走号。
    pub fn stable_walk(&self, source: usize) -> Option<usize> { self.walks.stable(source) }
    /// 从稳定分量号返回同批的源分量号。
    pub fn source_component(&self, stable: usize) -> Option<usize> { self.components.source(stable) }
    /// 从同批源分量号返回稳定分量号。
    pub fn stable_component(&self, source: usize) -> Option<usize> { self.components.stable(source) }

    /// 读取原精确点值。几何身份按真实横、纵坐标解释。
    pub fn point(&self, point: usize) -> Option<FragmentIntersectionPoint<'_, 's, 's, 's, 's>> {
        self.keys.source_walk_starts().source_partition().point(self.source_point(point)?)
    }

    /// 以稳定边号借出完整精确有向几何键。
    pub fn edge_key(&self, edge: usize) -> Option<CanonicalRegionBoundaryEdgeKey<'_, 's, 's, 's, 's>> {
        self.keys.source_walk_starts().source_partition().edge_key(self.source_edge(edge)?)
    }

    /// 读取精确载体与全部稳定引用。相邻源边在同一源游走区间内从尾回首，
    /// 规范起点的旋转保留这个循环后继。
    pub fn edge(&self, edge: usize) -> Option<StableRegionBoundaryEdge<'s>> {
        let part = self.keys.source_walk_starts().source_partition();
        let source_edge = self.source_edge(edge)?;
        let source_walk = index(*self.edge_walks.get(source_edge)?).ok()?;
        let range = part.walk(source_walk)?.edges;
        let next = source_edge.checked_add(1)?;
        let successor = if next == range.end { range.start } else { next };
        let record = part.edge(source_edge)?;
        let [start, end] = record.endpoints;
        Some(StableRegionBoundaryEdge {
            geometry: record.geometry,
            endpoints: [self.stable_point(start)?, self.stable_point(end)?],
            walk: self.stable_walk(source_walk)?,
            successor: self.stable_edge(successor)?,
            left_component: self.stable_component(record.left_component)?,
            right_component: self.stable_component(record.right_component)?,
        })
    }

    pub fn walk(&self, walk: usize) -> Option<StableRegionBoundaryWalk> {
        let part = self.keys.source_walk_starts().source_partition();
        let record = part.walk(self.source_walk(walk)?)?;
        Some(StableRegionBoundaryWalk {
            edge_count: record.edges.len(),
            left_component: self.stable_component(record.left_component)?,
        })
    }

    /// 按从规范起点出发的局部位置读取稳定边号。
    pub fn walk_edge(&self, walk: usize, position: usize) -> Option<usize> {
        let starts = self.keys.source_walk_starts();
        self.stable_edge(starts.edge_index(self.source_walk(walk)?, position)?)
    }

    /// 编号 0 为唯一无界外部。空区域也可读取该分量。
    pub fn component(&self, component: usize) -> Option<StableRegionBoundaryComponent> {
        let key = self.keys.component(self.source_component(component)?)?;
        Some(StableRegionBoundaryComponent { kind: key.kind(), member_count: key.member_count() })
    }

    /// 内部按键读取左邻游走，孔和外部按键读取右邻边。返回值处于对应稳定编号域。
    pub fn component_member(&self, component: usize, position: usize) -> Option<usize> {
        let key = self.keys.component(self.source_component(component)?)?;
        let source = key.member(position)?;
        match key.kind() {
            RegionComponentKind::Interior => self.stable_walk(source),
            RegionComponentKind::Exterior | RegionComponentKind::Hole => self.stable_edge(source),
        }
    }
}
