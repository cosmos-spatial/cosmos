use cosmos_foundation::{CancellationToken,Result};
use cosmos_graph_schema::*;
use cosmos_index::PermutationView;
use cosmos_memory::Building;
use cosmos_runtime::BudgetedBuffer;
use super::{checked::observe,presence::decode_presence};
/// 最终六段直接解码/借片后建立四真实视图，调用完整09C（含09B）。
/// 输入/map/Source全程保活，两lane借用仅本阶段；None载荷不解释为值。
/// O(n+m)/O(1)，精确整数，无申请、共享写或签发；错误和取消原样传播。
pub(super) fn verify_scalars(request:&DirectedRenumberingRequest<'_,'_>,source:&DirectedGraphSource<'_>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,candidate:&DirectedRenumberedGraphCandidateView<'_>,vertex_lane:&mut BudgetedBuffer<'_,u8,Building>,edge_lane:&mut BudgetedBuffer<'_,u8,Building>,cancel:CancellationToken<'_>)->Result<()>{
    let mut operation=observe(cancel);operation?;let old=request.old_source();
    let old_vf=request.old_vertex_full();let old_vp=request.old_vertex_partial();let old_ef=request.old_edge_full();let old_ep=request.old_edge_partial();
    let vf_words_result=candidate.vertex_full();let vf_words=vf_words_result?;
    let vp_words_result=candidate.vertex_present();let vp_words=vp_words_result?;
    let vv_words_result=candidate.vertex_partial();let vv_words=vv_words_result?;
    let ef_words_result=candidate.edge_full();let ef_words=ef_words_result?;
    let ep_words_result=candidate.edge_present();let ep_words=ep_words_result?;
    let ev_words_result=candidate.edge_partial();let ev_words=ev_words_result?;
    let mut vp=vertex_lane.loan();let mut ep=edge_lane.loan();let vp_ref=&mut vp;let ep_ref=&mut ep;
    operation=decode_presence(vp_words,vp_ref,cancel);operation?;operation=decode_presence(ep_words,ep_ref,cancel);operation?;
    let vp_slice=vp_ref.as_slice();let ep_slice=ep_ref.as_slice();
    let vf_result=VertexU64PropertyView::from_source(source,vf_words,cancel);let vf=vf_result?;let vf_ref=&vf;
    let vpartial_result=PartialVertexU64PropertyView::from_source(source,vp_slice,vv_words,cancel);let vpartial=vpartial_result?;let vpartial_ref=&vpartial;
    let ef_result=EdgeU64PropertyView::from_source(source,ef_words,cancel);let ef=ef_result?;let ef_ref=&ef;
    let epartial_result=PartialEdgeU64PropertyView::from_source(source,ep_slice,ev_words,cancel);let epartial=epartial_result?;let epartial_ref=&epartial;
    operation=crate::check_directed_u64_columns_renumbering(old,source,vertices,edges,old_vf,vf_ref,old_vp,vpartial_ref,old_ef,ef_ref,old_ep,epartial_ref,cancel);operation?;Ok(())
}
