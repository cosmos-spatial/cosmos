use cosmos_index::Domain;
use crate::{VertexKind, EdgeKind};

/// 有限有向多重图 G=(V,E,s,t) 的真实输入来源。
///
/// V=[0,n)，E=[0,m)，两条实际输入列等长且端点均在 V；孤立点、自环、
/// 平行边及输入顺序保留。字段仅本 source 组件可见；无复制、默认或重绑。
/// 位置借用内嵌的真实域，活跃位置阻止来源移动。输入在来源存活期不可写；
/// 无拥有载荷或共享可变状态，不建立图 Checker 资格。
pub struct DirectedGraphSource<'i> {
    pub(super) vertices: Domain<VertexKind>,
    pub(super) edges: Domain<EdgeKind>,
    pub(super) sources: &'i [u64],
    pub(super) targets: &'i [u64],
}

impl DirectedGraphSource<'_> {
    /// 借出本来源的真实顶点域；O(1)，长度不证明存储可分配。
    pub fn vertex_domain(&self) -> &Domain<VertexKind> { &self.vertices }

    /// 借出本来源的真实边域；O(1)，同长外来源仍为不同域。
    pub fn edge_domain(&self) -> &Domain<EdgeKind> { &self.edges }
}
