use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind,EdgeVertexReferenceView,PartialVertexEdgeReferenceView};
use cosmos_index::PermutationView;
use cosmos_memory::LoanBuffer;
use crate::checked;
/// 将全量E→V及部分V→E从旧图迁至最终新图的三个借用输出。
/// 写前依次取消、map四端、旧视图双域、长度/三容量、再取消；任一失败
/// 保持全部旧初始化前缀。成功预检后依参数序truncate，再按新V/E序用
/// 载体p搬运、目标q转换并在真实新目标域resolve；None实际写0/0。
/// 双append非事务：后次失败保留真实不齐前缀，不续算/不交Schema。
/// O(n+m)精确整数、O(1)控制、每步256实体；空步观察且无尾轮询。
/// 无申请/unsafe/回调/共享变更，输入与三个Loan由借用保持，不签发布。
pub fn build_directed_reference_columns(
    old_source:&DirectedGraphSource<'_>,new_source:&DirectedGraphSource<'_>,
    vertex_map:&PermutationView<'_,'_,'_,'_,VertexKind>,edge_map:&PermutationView<'_,'_,'_,'_,EdgeKind>,
    old_edge_vertex:&EdgeVertexReferenceView<'_,'_,'_>,old_vertex_edge:&PartialVertexEdgeReferenceView<'_,'_,'_,'_>,
    vertex_present:&mut LoanBuffer<'_,u8>,vertex_targets:&mut LoanBuffer<'_,u64>,edge_targets:&mut LoanBuffer<'_,u64>,cancel:CancellationToken<'_>
)->Result<()>{
    let mut operation=checked::observe(cancel);operation?;
    let old_v=old_source.vertex_domain();let new_v=new_source.vertex_domain();let old_e=old_source.edge_domain();let new_e=new_source.edge_domain();
    operation=vertex_map.check_domains(old_v,new_v);operation?;operation=edge_map.check_domains(old_e,new_e);operation?;
    operation=old_edge_vertex.check_source(old_source);operation?;operation=old_vertex_edge.check_source(old_source);operation?;
    let n64=new_v.len();let m64=new_e.len();let mut converted=checked::to_usize(n64);let n=converted?;converted=checked::to_usize(m64);let m=converted?;
    let mut capacity=vertex_present.capacity();let mut invalid=capacity<n;if invalid{return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    capacity=vertex_targets.capacity();invalid=capacity<n;if invalid{return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    capacity=edge_targets.capacity();invalid=capacity<m;if invalid{return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    operation=checked::observe(cancel);operation?;
    operation=vertex_present.truncate(0);operation?;operation=vertex_targets.truncate(0);operation?;operation=edge_targets.truncate(0);operation?;
    let mut next=0;let next_ref=&mut next;let mut stepped;let mut complete;
    loop{stepped=super::vertex_step::step(new_v,new_e,vertex_map,edge_map,old_vertex_edge,n,next_ref,vertex_present,vertex_targets,cancel);complete=stepped?;if complete{break;}}
    *next_ref=0;
    loop{stepped=super::edge_step::step(new_e,new_v,edge_map,vertex_map,old_edge_vertex,m,next_ref,edge_targets,cancel);complete=stepped?;if complete{break;}}
    Ok(())
}
