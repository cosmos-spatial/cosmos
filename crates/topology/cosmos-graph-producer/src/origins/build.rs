use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind,OriginalSourceKind,VertexOriginsView,EdgeOriginsView};
use cosmos_index::{Domain,PermutationView};use cosmos_memory::LoanBuffer;
use crate::checked::{observe,add64,to_usize};
/// 将固定R上的完整来源行按真实新序p搬运；R编号原样，保留重复/顺序/空行。
/// 先取消、map/旧关系双域绑定、四容量全预检，再取消固定点；此前失败保持
/// 四合法原前缀。全部通过才truncate并写首0，成功长度n+1/LV/m+1/LE。
/// 每步行头/出现合计至多256；一个末出现最多两append，失败只保留准确
/// 未完成前缀，不能续跑或交认证，公开重试从头预检重置。错身份为合同错，
/// 容量/换算为容量错，其余原样。O(n+m+LV+LE)/O(1)，四Loan排他，
/// 图/R/旧列/p/q全程保活，无申请/unsafe/回调/共享写，不签发布资格。
pub fn build_directed_origins(old:&DirectedGraphSource<'_>,new:&DirectedGraphSource<'_>,
 vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,
 originals:&Domain<OriginalSourceKind>,old_v:&VertexOriginsView<'_,'_,'_,'_>,old_e:&EdgeOriginsView<'_,'_,'_,'_>,
 vo:&mut LoanBuffer<'_,u64>,vt:&mut LoanBuffer<'_,u64>,eo:&mut LoanBuffer<'_,u64>,et:&mut LoanBuffer<'_,u64>,cancel:CancellationToken<'_>)->Result<()>{
 let mut operation=observe(cancel);operation?;
 let ov=old.vertex_domain();let nv=new.vertex_domain();let oe=old.edge_domain();let ne=new.edge_domain();
 operation=vertices.check_domains(ov,nv);operation?;operation=edges.check_domains(oe,ne);operation?;
 operation=old_v.check_binding(old,originals);operation?;operation=old_e.check_binding(old,originals);operation?;
 let n=nv.len();let m=ne.len();let mut numeric=old_v.total_target_count();let lv=numeric?;
 numeric=old_e.total_target_count();let le=numeric?;
 numeric=add64(n,1);let n_plus=numeric?;numeric=add64(m,1);let m_plus=numeric?;
 let mut converted=to_usize(n_plus);let need_vo=converted?;converted=to_usize(lv);let need_vt=converted?;
 converted=to_usize(m_plus);let need_eo=converted?;converted=to_usize(le);let need_et=converted?;
 let mut capacity=vo.capacity();let mut invalid=capacity<need_vo;if invalid{return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
 capacity=vt.capacity();invalid=capacity<need_vt;if invalid{return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
 capacity=eo.capacity();invalid=capacity<need_eo;if invalid{return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
 capacity=et.capacity();invalid=capacity<need_et;if invalid{return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
 operation=observe(cancel);operation?;
 operation=vo.truncate(0);operation?;operation=vt.truncate(0);operation?;operation=eo.truncate(0);operation?;operation=et.truncate(0);operation?;
 operation=vo.append(0);operation?;operation=eo.append(0);operation?;
 let mut row=0;let mut occurrence=0;let mut length=0;let mut emitted=0;let mut active=false;
 let row_ref=&mut row;let occurrence_ref=&mut occurrence;let length_ref=&mut length;let emitted_ref=&mut emitted;let active_ref=&mut active;
 let mut stepped;let mut complete;
 loop{stepped=super::vertex_step::step(nv,vertices,old_v,originals,n,lv,row_ref,occurrence_ref,length_ref,emitted_ref,active_ref,vo,vt,cancel);complete=stepped?;if complete{break;}}
 *row_ref=0;*occurrence_ref=0;*length_ref=0;*emitted_ref=0;*active_ref=false;
 loop{stepped=super::edge_step::step(ne,edges,old_e,originals,m,le,row_ref,occurrence_ref,length_ref,emitted_ref,active_ref,eo,et,cancel);complete=stepped?;if complete{break;}}
 Ok(())
}
