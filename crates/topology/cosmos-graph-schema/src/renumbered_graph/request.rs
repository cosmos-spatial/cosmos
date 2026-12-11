use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_index::Domain;
use crate::{DirectedGraphSource, OriginalSourceKind, VertexU64PropertyView,
    PartialVertexU64PropertyView, EdgeU64PropertyView, PartialEdgeU64PropertyView,
    VertexOriginsView, EdgeOriginsView, EdgeVertexReferenceView, PartialVertexEdgeReferenceView};
use crate::common::{observe, to_usize};

/// 本次指定的真实Source/R、两请求排列及八视图的共同只读借用。
/// 字段私有且无复制、替换或重绑出口；共同寿命是实际借用交集。只声明
/// 本次输入，不认证其业务历史或p的双射性。Source内嵌V/E域不另造身份。
pub struct DirectedRenumberingRequest<'a, 'i> {
    pub(super) old_source: &'a DirectedGraphSource<'i>,
    pub(super) originals: &'a Domain<OriginalSourceKind>,
    pub(super) requested_p_v: &'a [u64],
    pub(super) requested_p_e: &'a [u64],
    pub(super) old_vertex_full: &'a VertexU64PropertyView<'a, 'i, 'a>,
    pub(super) old_vertex_partial: &'a PartialVertexU64PropertyView<'a, 'i, 'a, 'a>,
    pub(super) old_edge_full: &'a EdgeU64PropertyView<'a, 'i, 'a>,
    pub(super) old_edge_partial: &'a PartialEdgeU64PropertyView<'a, 'i, 'a, 'a>,
    pub(super) old_vertex_origins: &'a VertexOriginsView<'a, 'a, 'a, 'a>,
    pub(super) old_edge_origins: &'a EdgeOriginsView<'a, 'a, 'a, 'a>,
    pub(super) old_edge_vertex_reference: &'a EdgeVertexReferenceView<'a, 'i, 'a>,
    pub(super) old_vertex_edge_reference: &'a PartialVertexEdgeReferenceView<'a, 'i, 'a, 'a>,
}

impl<'a, 'i> DirectedRenumberingRequest<'a, 'i> {
    /// 先取消，再完整核八视图的真实绑定及p精确长度；空域仍核身份。
    /// 失败原样返回设施错误，错绑定ContractMismatch，错长度CandidateRejected。
    /// 成功不写输入、不申请或签发排列资格；精确整数，O(1)控制和时间，
    /// 所有借用持续保活且禁止冲突修改，无unsafe、回调或并发写入。
    pub fn from_views(
        old_source: &'a DirectedGraphSource<'i>, originals: &'a Domain<OriginalSourceKind>,
        requested_p_v: &'a [u64], requested_p_e: &'a [u64],
        old_vertex_full: &'a VertexU64PropertyView<'a, 'i, 'a>,
        old_vertex_partial: &'a PartialVertexU64PropertyView<'a, 'i, 'a, 'a>,
        old_edge_full: &'a EdgeU64PropertyView<'a, 'i, 'a>,
        old_edge_partial: &'a PartialEdgeU64PropertyView<'a, 'i, 'a, 'a>,
        old_vertex_origins: &'a VertexOriginsView<'a, 'a, 'a, 'a>,
        old_edge_origins: &'a EdgeOriginsView<'a, 'a, 'a, 'a>,
        old_edge_vertex_reference: &'a EdgeVertexReferenceView<'a, 'i, 'a>,
        old_vertex_edge_reference: &'a PartialVertexEdgeReferenceView<'a, 'i, 'a, 'a>,
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let mut operation = observe(cancel); operation?;
        operation = old_vertex_full.check_source(old_source); operation?;
        operation = old_vertex_partial.check_source(old_source); operation?;
        operation = old_edge_full.check_source(old_source); operation?;
        operation = old_edge_partial.check_source(old_source); operation?;
        operation = old_edge_vertex_reference.check_source(old_source); operation?;
        operation = old_vertex_edge_reference.check_source(old_source); operation?;
        operation = old_vertex_origins.check_binding(old_source, originals); operation?;
        operation = old_edge_origins.check_binding(old_source, originals); operation?;
        let old_v = old_source.vertex_domain(); let old_e = old_source.edge_domain();
        let n = old_v.len(); let m = old_e.len();
        let mut converted = to_usize(n); let n_usize = converted?;
        converted = to_usize(m); let m_usize = converted?;
        let mut actual = requested_p_v.len(); let mut invalid = actual != n_usize;
        if invalid { let error = Error::new(ErrorCode::CandidateRejected); return Err(error); }
        actual = requested_p_e.len(); invalid = actual != m_usize;
        if invalid { let error = Error::new(ErrorCode::CandidateRejected); return Err(error); }
        let assembled = Self { old_source, originals, requested_p_v, requested_p_e,
            old_vertex_full, old_vertex_partial, old_edge_full, old_edge_partial,
            old_vertex_origins, old_edge_origins, old_edge_vertex_reference, old_vertex_edge_reference };
        Ok(assembled)
    }
}
