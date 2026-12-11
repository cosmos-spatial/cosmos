use cosmos_foundation::{CancellationToken,Result};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind,VertexU64PropertyView,PartialVertexU64PropertyView,EdgeU64PropertyView,PartialEdgeU64PropertyView};
use cosmos_index::PermutationView;

/// 先真实09B端点，再八view身份含空，最后按旧V/E独立核四类精确保持。
///
/// map为完整双射，Source/view/p/q原生借用保活；同Source自同构允许。
/// full精确u64，partial按Option语义：Some0≠None，None/None不比原始载荷。
/// 错身份ContractMismatch、业务不保持CandidateRejected，取消/设施错误原传。
/// O(n+m)时间/O(1)控制，每步≤256实体，空步也先取消、末步无尾观察；
/// 不依Producer、不复用搬运循环/游标，无申请/unsafe/回调或输入写入。
/// 成功仅证明本次四列和端点保持，不签新版本、来源或拥有发布资格。
pub fn check_directed_u64_columns_renumbering(
    old:&DirectedGraphSource<'_>,new:&DirectedGraphSource<'_>,
    vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,
    old_vertex_full:&VertexU64PropertyView<'_,'_,'_>,new_vertex_full:&VertexU64PropertyView<'_,'_,'_>,
    old_vertex_partial:&PartialVertexU64PropertyView<'_,'_,'_,'_>,new_vertex_partial:&PartialVertexU64PropertyView<'_,'_,'_,'_>,
    old_edge_full:&EdgeU64PropertyView<'_,'_,'_>,new_edge_full:&EdgeU64PropertyView<'_,'_,'_>,
    old_edge_partial:&PartialEdgeU64PropertyView<'_,'_,'_,'_>,new_edge_partial:&PartialEdgeU64PropertyView<'_,'_,'_,'_>,cancel:CancellationToken<'_>)->Result<()> {
    let mut operation=crate::check_directed_endpoint_renumbering(old,new,vertices,edges,cancel); operation?;
    operation=old_vertex_full.check_source(old); operation?;
    operation=new_vertex_full.check_source(new); operation?;
    operation=old_vertex_partial.check_source(old); operation?;
    operation=new_vertex_partial.check_source(new); operation?;
    operation=old_edge_full.check_source(old); operation?;
    operation=new_edge_full.check_source(new); operation?;
    operation=old_edge_partial.check_source(old); operation?;
    operation=new_edge_partial.check_source(new); operation?;
    let old_v=old.vertex_domain(); let old_e=old.edge_domain(); let n=old_v.len(); let m=old_e.len();
    let mut next=0u64; let next_ref=&mut next; let mut stepped; let mut complete;
    loop {stepped=super::vertex_step::step(old_v,vertices,old_vertex_full,new_vertex_full,old_vertex_partial,new_vertex_partial,n,next_ref,cancel);complete=stepped?;if complete{break;}}
    *next_ref=0;
    loop {stepped=super::edge_step::step(old_e,edges,old_edge_full,new_edge_full,old_edge_partial,new_edge_partial,m,next_ref,cancel);complete=stepped?;if complete{break;}}
    Ok(())
}