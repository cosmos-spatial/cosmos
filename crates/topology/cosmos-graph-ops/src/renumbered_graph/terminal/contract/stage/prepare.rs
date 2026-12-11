//! 用稳定公开组合真实建立空图 Prepared；不制造 Checked 或 receipt。
use cosmos_foundation::{CancellationToken, Result};
use cosmos_graph_checker::PreparedDirectedRenumberedGraph;
use cosmos_graph_schema::*;
use cosmos_index::Domain;
use cosmos_runtime::ResourceLedger;

/// 以同一 Source、R=7、八视图及同一 Request 准备真实拥有结果。
/// offsets 必须各为 [0]；其余片为空，所有局部声明在返回前结束。
/// 失败返回原 Error，稳定 prepare 负责其未发布 owner 的完整回收；成功仅借 ledger。
/// 时间、控制空间 O(1)，精确整数；空图仍有完整最终块，无身份弱化或共享写。
pub(super) fn prepare_empty<'l>(vertex_offsets: &[u64], edge_offsets: &[u64], ledger: &'l ResourceLedger, token: CancellationToken<'_>) -> Result<PreparedDirectedRenumberedGraph<'l>> {
    let empty64: &[u64] = &[];
    let empty8: &[u8] = &[];
    let source_result = DirectedGraphSource::new(0, empty64, empty64, token);
    let source = match source_result { Ok(matched_source) => matched_source, Err(error) => return Err(error) };
    let source_ref = &source;
    let originals = Domain::<OriginalSourceKind>::new(7);
    let originals_ref = &originals;
    let vf_result = VertexU64PropertyView::from_source(source_ref, empty64, token);
    let vf = match vf_result { Ok(matched_vf) => matched_vf, Err(error) => return Err(error) };
    let vf_ref = &vf;
    let vp_result = PartialVertexU64PropertyView::from_source(source_ref, empty8, empty64, token);
    let vp = match vp_result { Ok(matched_vp) => matched_vp, Err(error) => return Err(error) };
    let vp_ref = &vp;
    let ef_result = EdgeU64PropertyView::from_source(source_ref, empty64, token);
    let ef = match ef_result { Ok(matched_ef) => matched_ef, Err(error) => return Err(error) };
    let ef_ref = &ef;
    let ep_result = PartialEdgeU64PropertyView::from_source(source_ref, empty8, empty64, token);
    let ep = match ep_result { Ok(matched_ep) => matched_ep, Err(error) => return Err(error) };
    let ep_ref = &ep;
    let vo_result = VertexOriginsView::from_source(source_ref, originals_ref, vertex_offsets, empty64, token);
    let vo = match vo_result { Ok(matched_vo) => matched_vo, Err(error) => return Err(error) };
    let vo_ref = &vo;
    let eo_result = EdgeOriginsView::from_source(source_ref, originals_ref, edge_offsets, empty64, token);
    let eo = match eo_result { Ok(matched_eo) => matched_eo, Err(error) => return Err(error) };
    let eo_ref = &eo;
    let ev_result = EdgeVertexReferenceView::from_source(source_ref, empty64, token);
    let ev = match ev_result { Ok(matched_ev) => matched_ev, Err(error) => return Err(error) };
    let ev_ref = &ev;
    let ve_result = PartialVertexEdgeReferenceView::from_source(source_ref, empty8, empty64, token);
    let ve = match ve_result { Ok(matched_ve) => matched_ve, Err(error) => return Err(error) };
    let ve_ref = &ve;
    let request_result = DirectedRenumberingRequest::from_views(source_ref, originals_ref, empty64, empty64, vf_ref, vp_ref, ef_ref, ep_ref, vo_ref, eo_ref, ev_ref, ve_ref, token);
    let request = match request_result { Ok(matched_request) => matched_request, Err(error) => return Err(error) };
    let request_ref = &request;
    let prepared_result = crate::prepare_directed_renumbered_graph_result(request_ref, ledger, token);
    prepared_result
}
