use cosmos_foundation::{CancellationToken,Result};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind,EdgeVertexReferenceView,PartialVertexEdgeReferenceView};
use cosmos_index::PermutationView;
/// 先真实09B核端点，再核四引用视图真实双域，按旧实体序独立核两保持式。
/// 全量a'(qE(e))=qV(a(e))；部分先核Some/None，Some再核目标qE。
/// None/None不比较无语义载荷。任何错绑ContractMismatch，保持失败
/// CandidateRejected，设施错原样传播。O(n+m)、O(1)控制，精确整数；
/// 每步256，空步观察，末步无尾轮询，无分配/写入/Producer依赖/共享变更。
/// 调用方保活两图、双map及四视图；成功不代全部字段、来源或拥有发布。
pub fn check_directed_reference_columns_renumbering(old_source:&DirectedGraphSource<'_>,new_source:&DirectedGraphSource<'_>,vertex_map:&PermutationView<'_,'_,'_,'_,VertexKind>,edge_map:&PermutationView<'_,'_,'_,'_,EdgeKind>,old_edge_vertex:&EdgeVertexReferenceView<'_,'_,'_>,new_edge_vertex:&EdgeVertexReferenceView<'_,'_,'_>,old_vertex_edge:&PartialVertexEdgeReferenceView<'_,'_,'_,'_>,new_vertex_edge:&PartialVertexEdgeReferenceView<'_,'_,'_,'_>,cancel:CancellationToken<'_>)->Result<()>{
    let mut operation=crate::check_directed_endpoint_renumbering(old_source,new_source,vertex_map,edge_map,cancel);operation?;
    operation=old_edge_vertex.check_source(old_source);operation?;operation=new_edge_vertex.check_source(new_source);operation?;
    operation=old_vertex_edge.check_source(old_source);operation?;operation=new_vertex_edge.check_source(new_source);operation?;
    let old_v=old_source.vertex_domain();let old_e=old_source.edge_domain();let new_v=new_source.vertex_domain();let new_e=new_source.edge_domain();
    let n=old_v.len();let m=old_e.len();let mut next=0;let next_ref=&mut next;let mut stepped;let mut complete;
    loop{stepped=super::vertex_step::step(old_v,new_e,vertex_map,edge_map,old_vertex_edge,new_vertex_edge,n,next_ref,cancel);complete=stepped?;if complete{break;}}
    *next_ref=0;
    loop{stepped=super::edge_step::step(old_e,new_v,edge_map,vertex_map,old_edge_vertex,new_edge_vertex,m,next_ref,cancel);complete=stepped?;if complete{break;}}
    Ok(())
}
