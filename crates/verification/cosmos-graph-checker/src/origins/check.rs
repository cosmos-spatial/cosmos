use cosmos_foundation::{CancellationToken,Result};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind,OriginalSourceKind,VertexOriginsView,EdgeOriginsView};
use cosmos_index::{Domain,PermutationView};
/// 真实09B先行，再核四来源的实际图/R绑定，按全部旧行及出现经q独立比较。
/// 保持行归属、顺序、重复和空行，R编号固定；不依赖Producer、写前缀或其
/// 完成声明。错身份含空为ContractMismatch，长度/出现不同CandidateRejected，
/// 其余原样。O(n+m+LV+LE)/O(1)，每步行头/出现合计≤256且空步观察取消。
/// 两图/R/四关系/p/q只读保活，无申请/unsafe/回调/共享写；不证明外部业务
/// 事实或拥有发布。共享Domain/Relation读取是明确TCB，并非完全独立。
pub fn check_directed_origins_renumbering(old:&DirectedGraphSource<'_>,new:&DirectedGraphSource<'_>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,originals:&Domain<OriginalSourceKind>,old_v:&VertexOriginsView<'_,'_,'_,'_>,new_v:&VertexOriginsView<'_,'_,'_,'_>,old_e:&EdgeOriginsView<'_,'_,'_,'_>,new_e:&EdgeOriginsView<'_,'_,'_,'_>,cancel:CancellationToken<'_>)->Result<()>{
 let mut operation=crate::check_directed_endpoint_renumbering(old,new,vertices,edges,cancel);operation?;
 operation=old_v.check_binding(old,originals);operation?;operation=new_v.check_binding(new,originals);operation?;
 operation=old_e.check_binding(old,originals);operation?;operation=new_e.check_binding(new,originals);operation?;
 let ov=old.vertex_domain();let oe=old.edge_domain();let n=ov.len();let m=oe.len();
 let mut row=0;let mut occurrence=0;let mut length=0;let mut active=false;
 let row_ref=&mut row;let occurrence_ref=&mut occurrence;let length_ref=&mut length;let active_ref=&mut active;
 let mut stepped;let mut complete;
 loop{stepped=super::vertex_step::step(ov,vertices,old_v,new_v,originals,n,row_ref,occurrence_ref,length_ref,active_ref,cancel);complete=stepped?;if complete{break;}}
 *row_ref=0;*occurrence_ref=0;*length_ref=0;*active_ref=false;
 loop{stepped=super::edge_step::step(oe,edges,old_e,new_e,originals,m,row_ref,occurrence_ref,length_ref,active_ref,cancel);complete=stepped?;if complete{break;}}
 Ok(())
}
