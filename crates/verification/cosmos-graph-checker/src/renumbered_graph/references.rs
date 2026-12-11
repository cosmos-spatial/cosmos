use cosmos_foundation::{CancellationToken,Result};
use cosmos_graph_schema::*;
use cosmos_index::PermutationView;
use cosmos_memory::Building;
use cosmos_runtime::BudgetedBuffer;
use super::{checked::observe,presence::decode_presence};
/// scalar借用已结束后重新解码顶点lane；完整09E核Some/None及目标q转换。
/// 最终双域来自同Source；O(n+m)/O(1)，精确整数，无申请/共享写，错误原传。
pub(super) fn verify_references(request:&DirectedRenumberingRequest<'_,'_>,source:&DirectedGraphSource<'_>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,candidate:&DirectedRenumberedGraphCandidateView<'_>,vertex_lane:&mut BudgetedBuffer<'_,u8,Building>,cancel:CancellationToken<'_>)->Result<()>{
    let mut operation=observe(cancel);operation?;let old=request.old_source();let old_ev=request.old_edge_vertex_reference();let old_ve=request.old_vertex_edge_reference();
    let ev_words_result=candidate.edge_vertex_targets();let ev_words=ev_words_result?;
    let vp_words_result=candidate.vertex_edge_present();let vp_words=vp_words_result?;
    let vt_words_result=candidate.vertex_edge_targets();let vt_words=vt_words_result?;
    let mut present=vertex_lane.loan();let present_ref=&mut present;operation=decode_presence(vp_words,present_ref,cancel);operation?;let present_slice=present_ref.as_slice();
    let ev_result=EdgeVertexReferenceView::from_source(source,ev_words,cancel);let ev=ev_result?;let ev_ref=&ev;
    let ve_result=PartialVertexEdgeReferenceView::from_source(source,present_slice,vt_words,cancel);let ve=ve_result?;let ve_ref=&ve;
    operation=crate::check_directed_reference_columns_renumbering(old,source,vertices,edges,old_ev,ev_ref,old_ve,ve_ref,cancel);operation?;Ok(())
}
