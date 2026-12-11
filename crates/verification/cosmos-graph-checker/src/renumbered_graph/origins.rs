use cosmos_foundation::{CancellationToken,Result};
use cosmos_graph_schema::*;
use cosmos_index::PermutationView;
use cosmos_memory::Building;
use cosmos_runtime::BudgetedBuffer;
use super::{checked::observe,presence::decode_presence};
/// 使用Request同一R与最终四来源段，完整核有序空行/出现/重复及真实载体。
/// 复用完整09D（含09B），O(n+m+LV+LE)/O(1)，无申请/写入，设施错原传。
pub(super) fn verify_origins(request:&DirectedRenumberingRequest<'_,'_>,source:&DirectedGraphSource<'_>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,candidate:&DirectedRenumberedGraphCandidateView<'_>,cancel:CancellationToken<'_>)->Result<()>{
    let mut operation=observe(cancel);operation?;let old=request.old_source();let originals=request.originals();
    let old_vo=request.old_vertex_origins();let old_eo=request.old_edge_origins();
    let vo_result=candidate.vertex_origin_offsets();let vo=vo_result?;
    let vt_result=candidate.vertex_origin_targets();let vt=vt_result?;
    let eo_result=candidate.edge_origin_offsets();let eo=eo_result?;
    let et_result=candidate.edge_origin_targets();let et=et_result?;
    let vertex_result=VertexOriginsView::from_source(source,originals,vo,vt,cancel);let vertex=vertex_result?;let vertex_ref=&vertex;
    let edge_result=EdgeOriginsView::from_source(source,originals,eo,et,cancel);let edge=edge_result?;let edge_ref=&edge;
    operation=crate::check_directed_origins_renumbering(old,source,vertices,edges,originals,old_vo,vertex_ref,old_eo,edge_ref,cancel);operation?;Ok(())
}
