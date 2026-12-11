use cosmos_foundation::Result;
use cosmos_index::Position;
use crate::{VertexKind, EdgeKind};
use crate::common::{read64, to_usize};
use super::DirectedGraphSource;

impl DirectedGraphSource<'_> {
    /// 先由本真实 E 域解析，再读真实源端点并形成借本 V 域的位置。
    /// 错域优先返回 ContractMismatch；内部范围错误为 IIV，换算不可表示
    /// 为容量错误。O(1)，无分配、回调或共享写入；返回位置不延长输入寿命。
    pub fn edge_source(&self, edge: Position<'_, EdgeKind>) -> Result<Position<'_, VertexKind>> {
        let mut numeric = self.edges.resolve(edge);
        let index64 = numeric?;
        let converted = to_usize(index64);
        let index = converted?;
        numeric = read64(self.sources, index);
        let endpoint = numeric?;
        self.vertices.position(endpoint)
    }

    /// 按与 edge_source 相同的真实来源顺序返回目标顶点位置。
    /// O(1)，错域 ContractMismatch，内部范围错误 IIV，无分配或共享写入。
    pub fn edge_target(&self, edge: Position<'_, EdgeKind>) -> Result<Position<'_, VertexKind>> {
        let mut numeric = self.edges.resolve(edge);
        let index64 = numeric?;
        let converted = to_usize(index64);
        let index = converted?;
        numeric = read64(self.targets, index);
        let endpoint = numeric?;
        self.vertices.position(endpoint)
    }
}
