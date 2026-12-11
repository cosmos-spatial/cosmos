use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_index::Position;
use crate::EdgeKind;
use crate::common::{read64, to_usize};
use super::TopologyCsrCandidateView;

impl TopologyCsrCandidateView<'_, '_, '_> {
    /// 先核真实 E 位置，再读候选源列原值；值不升级为受信顶点位置。
    /// 错域 ContractMismatch，内部范围错误 IIV，O(1)，无分配或写入。
    pub fn source_value(&self, edge: Position<'_, EdgeKind>) -> Result<u64> {
        let start = 2;
        self.read_edge_column(edge, start)
    }

    /// 按同一实际 E 位置读取候选目标列原值；失败/复杂度同 source_value。
    pub fn target_value(&self, edge: Position<'_, EdgeKind>) -> Result<u64> {
        let start = self.layout.target_start;
        self.read_edge_column(edge, start)
    }

    /// start 只来自固定源起点或已受检 Layout；E.resolve 先于任何机器读取。
    /// 由 index<m 与对应段长度 m 得 absolute 在完整块内；O(1)，安全读。
    fn read_edge_column(&self, edge: Position<'_, EdgeKind>, start: usize) -> Result<u64> {
        let edges = self.source.edge_domain();
        let numeric = edges.resolve(edge);
        let index64 = numeric?;
        let converted = to_usize(index64);
        let index = converted?;
        let absolute = start + index;
        read64(self.packed, absolute)
    }

    /// 读取 0..=n 的偏移边界原值，越界 IIV；不验证单调或首末值。
    /// Layout 已证起点加有效 index 不溢出；O(1)，无申请、panic 或写入。
    pub fn offset_value(&self, boundary: u64) -> Result<u64> {
        let vertices = self.source.vertex_domain();
        let n = vertices.len();
        let invalid = boundary > n;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        let converted = to_usize(boundary);
        let index = converted?;
        let absolute = self.layout.offsets_start + index;
        read64(self.packed, absolute)
    }

    /// 读取 slot<m 的邻接边号原值，越界 IIV；不证明边号有效、覆盖或行归属。
    /// O(1)，安全读取已受检区间，无申请、回调或共享写入。
    pub fn out_edge_value(&self, slot: u64) -> Result<u64> {
        let edges = self.source.edge_domain();
        let m = edges.len();
        let invalid = slot >= m;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        let converted = to_usize(slot);
        let index = converted?;
        let absolute = self.layout.out_edges_start + index;
        read64(self.packed, absolute)
    }
}
