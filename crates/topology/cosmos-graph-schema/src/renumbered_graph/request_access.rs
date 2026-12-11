use cosmos_foundation::Result;
use cosmos_index::Domain;
use crate::{DirectedGraphSource, OriginalSourceKind, VertexU64PropertyView, PartialVertexU64PropertyView, EdgeU64PropertyView, PartialEdgeU64PropertyView, VertexOriginsView, EdgeOriginsView, EdgeVertexReferenceView, PartialVertexEdgeReferenceView};
use super::DirectedRenumberingRequest;
impl<'a,'i> DirectedRenumberingRequest<'a,'i> {
    pub fn old_source(&self) -> &'a DirectedGraphSource<'i> { self.old_source }
    pub fn originals(&self) -> &'a Domain<OriginalSourceKind> { self.originals }
    pub fn requested_p_v(&self) -> &'a [u64] { self.requested_p_v }
    pub fn requested_p_e(&self) -> &'a [u64] { self.requested_p_e }
    pub fn old_vertex_full(&self) -> &'a VertexU64PropertyView<'a,'i,'a> { self.old_vertex_full }
    pub fn old_vertex_partial(&self) -> &'a PartialVertexU64PropertyView<'a,'i,'a,'a> { self.old_vertex_partial }
    pub fn old_edge_full(&self) -> &'a EdgeU64PropertyView<'a,'i,'a> { self.old_edge_full }
    pub fn old_edge_partial(&self) -> &'a PartialEdgeU64PropertyView<'a,'i,'a,'a> { self.old_edge_partial }
    pub fn old_vertex_origins(&self) -> &'a VertexOriginsView<'a,'a,'a,'a> { self.old_vertex_origins }
    pub fn old_edge_origins(&self) -> &'a EdgeOriginsView<'a,'a,'a,'a> { self.old_edge_origins }
    pub fn old_edge_vertex_reference(&self) -> &'a EdgeVertexReferenceView<'a,'i,'a> { self.old_edge_vertex_reference }
    pub fn old_vertex_edge_reference(&self) -> &'a PartialVertexEdgeReferenceView<'a,'i,'a,'a> { self.old_vertex_edge_reference }
    /// 从真实域及完整来源关系读形状；R长度不从出现数推定。O(1)，无申请。
    pub fn shape(&self) -> Result<(u64,u64,u64,u64,u64)> {
        let source = self.old_source(); let originals = self.originals();
        let vertices = source.vertex_domain(); let edges = source.edge_domain();
        let vo = self.old_vertex_origins(); let eo = self.old_edge_origins();
        let n = vertices.len(); let m = edges.len(); let r = originals.len();
        let mut numeric = vo.total_target_count(); let lv = numeric?;
        numeric = eo.total_target_count(); let le = numeric?;
        let assembled = (n,m,r,lv,le); Ok(assembled)
    }
}
