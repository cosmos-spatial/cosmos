use cosmos_foundation::{CancellationToken,Result};
use cosmos_graph_schema::{DirectedGraphSource,DirectedRenumberedGraphCandidateView,TopologyCsrCandidateView};
use super::checked::observe;
/// 精确前五段复用真实crate-private完整CSR循环；不调用Producer或扩大旧签发权限。
/// 先全部offsets再全部rows，有限同基数单射证每边恰一次，O(n+m)/O(1)，无申请。
pub(super) fn verify_csr(source:&DirectedGraphSource<'_>,candidate:&DirectedRenumberedGraphCandidateView<'_>,cancel:CancellationToken<'_>)->Result<()>{
    let mut operation=observe(cancel);operation?;let prefix_result=candidate.csr_prefix();let prefix=prefix_result?;
    let decoded=TopologyCsrCandidateView::from_packed(source,prefix,cancel);let view=decoded?;let view_ref=&view;
    let vertices=source.vertex_domain();let edges=source.edge_domain();let n=vertices.len();let m=edges.len();
    operation=crate::offsets::offsets_loop(view_ref,n,m,cancel);operation?;
    operation=crate::rows::rows_loop(source,view_ref,n,m,cancel);operation?;Ok(())
}
