use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_add,checked_mul,checked_sub,checked_usize_to_u64};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind,EdgeVertexReferenceView as F,PartialVertexEdgeReferenceView as P};
use cosmos_index::{check_permutation,PermutationView};
use cosmos_memory::{BufferLayout,Building,bitmap_storage_bytes};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot};
use super::{host_cost,arithmetic::size};
pub(super) type Plan=(BufferLayout<u64>,BufferLayout<u64>,BufferLayout<u8>,BufferLayout<u8>);
pub(super) type Outcome=(Result<()>,LedgerSnapshot);

/// 受限私有宿主：八个u64片、一个u8片的全部实际范围及独立state计B。
/// 非空九范围须相互不重叠且与state分离；四真实Layout及六owner计D。
/// 先取消再受检规划及完整控制E；run释放所有存储后seal，原业务错保持，
/// 仅成功末取消。O(n+m)，动态D固定，无输入写/回调/发布，不代机器栈。
pub(super) fn references_round_trip(old_n:u64,new_n:u64,old_sources:&[u64],old_targets:&[u64],new_sources:&[u64],new_targets:&[u64],p_v:&[u64],p_e:&[u64],old_edge_vertex_values:&[u64],old_vertex_edge_values:&[u64],old_vertex_edge_present:&[u8],reserve_shortfall:u64,state:&CancellationState)->Result<Outcome>{
 let token=state.token();let observed=observe(token);observed?;
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=borrowed_bytes(old_sources,old_targets,new_sources,new_targets,p_v,p_e,old_edge_vertex_values,old_vertex_edge_values,old_vertex_edge_present);let borrowed=numeric?;
 let source_len=old_sources.len();let mut checked=checked_usize_to_u64(source_len);numeric=checked.ok_or(size_error);let m=numeric?;
 let planned=workspace_plan(old_n,m);let plan=planned?;let(v_layout,e_layout,marks_layout,present_layout)=plan;
 numeric=host_cost::host_control_cost();let control=numeric?;
 let dv=v_layout.allocation_bytes();let de=e_layout.allocation_bytes();let db=marks_layout.allocation_bytes();let dp=present_layout.allocation_bytes();
 checked=checked_mul(dv,2);numeric=checked.ok_or(size_error);let two_v=numeric?;
 checked=checked_mul(de,2);numeric=checked.ok_or(size_error);let two_e=numeric?;
 checked=checked_add(two_v,two_e);numeric=checked.ok_or(size_error);let mut payload=numeric?;
 checked=checked_add(payload,db);numeric=checked.ok_or(size_error);payload=numeric?;
 checked=checked_add(payload,dp);numeric=checked.ok_or(size_error);payload=numeric?;
 checked=checked_add(borrowed,control);numeric=checked.ok_or(size_error);let subtotal=numeric?;
 checked=checked_add(subtotal,payload);numeric=checked.ok_or(size_error);let limit=numeric?;
 checked=checked_sub(limit,reserve_shortfall);numeric=checked.ok_or(size_error);let reserved=numeric?;
 let created=ResourceLedger::new(borrowed,control,reserved,limit);let ledger=created?;let ledger_ref=&ledger;
 let business=run(old_n,new_n,old_sources,old_targets,new_sources,new_targets,p_v,p_e,old_edge_vertex_values,old_vertex_edge_values,old_vertex_edge_present,v_layout,e_layout,marks_layout,present_layout,ledger_ref,token);
 let finished=finish(business,ledger_ref,token);finished
}

/// 顺序计完整实际范围，不构造临时切片表；调用者保证非空范围分离。
pub(super) fn borrowed_bytes(old_sources:&[u64],old_targets:&[u64],new_sources:&[u64],new_targets:&[u64],p_v:&[u64],p_e:&[u64],old_edge_vertex_values:&[u64],old_vertex_edge_values:&[u64],old_vertex_edge_present:&[u8])->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let mut total=0;let mut numeric;let mut item;let mut checked;
 numeric=column_bytes64(old_sources);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes64(old_targets);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes64(new_sources);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes64(new_targets);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes64(p_v);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes64(p_e);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes64(old_edge_vertex_values);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes64(old_vertex_edge_values);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes8(old_vertex_edge_present);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 checked=const{size::<CancellationState>()};numeric=checked.ok_or(size_error);item=numeric?;
 checked=checked_add(total,item);numeric=checked.ok_or(size_error);numeric
}
/// 位图按max(n,m)取得真实字节布局；usize→u64受检，不凭长度替代Layout。
pub(super) fn workspace_plan(n:u64,m:u64)->Result<Plan>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let larger=n>m;let bits=if larger{n}else{m};
 let mut wide=BufferLayout::<u64>::for_capacity(n);let v=wide?;wide=BufferLayout::<u64>::for_capacity(m);let e=wide?;
 let bytes_result=bitmap_storage_bytes(bits);let bytes=bytes_result?;
 let checked=checked_usize_to_u64(bytes);let numeric=checked.ok_or(size_error);let capacity8=numeric?;
 let mut narrow=BufferLayout::<u8>::for_capacity(capacity8);let marks=narrow?;narrow=BufferLayout::<u8>::for_capacity(n);let present=narrow?;
 let plan=(v,e,marks,present);Ok(plan)
}
/// Source及旧Schema先于申请；六owner按qV/qE/位图/presence/Vtargets/Etargets取得。
/// 错误沿真实RAII归还，正常清理在全部借用结束后逆序drop；实际存储先于退账。
pub(super) fn run(old_n:u64,new_n:u64,old_sources:&[u64],old_targets:&[u64],new_sources:&[u64],new_targets:&[u64],p_v:&[u64],p_e:&[u64],old_edge_vertex_values:&[u64],old_vertex_edge_values:&[u64],old_vertex_edge_present:&[u8],v_layout:BufferLayout<u64>,e_layout:BufferLayout<u64>,marks_layout:BufferLayout<u8>,present_layout:BufferLayout<u8>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<()>{
 let old_result=DirectedGraphSource::new(old_n,old_sources,old_targets,token);let old=old_result?;
 let new_result=DirectedGraphSource::new(new_n,new_sources,new_targets,token);let new=new_result?;let old_ref=&old;let new_ref=&new;
 let full_result=F::from_source(old_ref,old_edge_vertex_values,token);let full=full_result?;
 let partial_result=P::from_source(old_ref,old_vertex_edge_present,old_vertex_edge_values,token);let partial=partial_result?;
 let full_ref=&full;let partial_ref=&partial;
 let mut allocated64=BudgetedBuffer::try_allocate(ledger,v_layout);let mut q_v=allocated64?;
 allocated64=BudgetedBuffer::try_allocate(ledger,e_layout);let mut q_e=allocated64?;
 let mut allocated8=BudgetedBuffer::try_allocate(ledger,marks_layout);let mut marks=allocated8?;
 allocated8=BudgetedBuffer::try_allocate(ledger,present_layout);let mut present=allocated8?;
 allocated64=BudgetedBuffer::try_allocate(ledger,v_layout);let mut v_targets=allocated64?;
 allocated64=BudgetedBuffer::try_allocate(ledger,e_layout);let mut e_targets=allocated64?;
 let business=with_maps(old_ref,new_ref,p_v,p_e,full_ref,partial_ref,&mut q_v,&mut q_e,&mut marks,&mut present,&mut v_targets,&mut e_targets,token);
 core::mem::drop(e_targets);core::mem::drop(v_targets);core::mem::drop(present);core::mem::drop(marks);core::mem::drop(q_e);core::mem::drop(q_v);business
}
/// 两q/map同时保活；同位图owner两次重新loan并完整prepare/reset，不继承标记。
fn with_maps(old:&DirectedGraphSource<'_>,new:&DirectedGraphSource<'_>,p_v:&[u64],p_e:&[u64],full:&F<'_,'_,'_>,partial:&P<'_,'_,'_,'_>,q_v_owner:&mut BudgetedBuffer<'_,u64,Building>,q_e_owner:&mut BudgetedBuffer<'_,u64,Building>,marks_owner:&mut BudgetedBuffer<'_,u8,Building>,present:&mut BudgetedBuffer<'_,u8,Building>,v_targets:&mut BudgetedBuffer<'_,u64,Building>,e_targets:&mut BudgetedBuffer<'_,u64,Building>,token:CancellationToken<'_>)->Result<()>{
 let old_v=old.vertex_domain();let new_v=new.vertex_domain();let old_e=old.edge_domain();let new_e=new.edge_domain();let mut q_v=q_v_owner.loan();let mut q_e=q_e_owner.loan();
 let vertex_marks=marks_owner.loan();let vertices_result=check_permutation(old_v,new_v,p_v,&mut q_v,vertex_marks,token);let vertices=vertices_result?;
 let edge_marks=marks_owner.loan();let edges_result=check_permutation(old_e,new_e,p_e,&mut q_e,edge_marks,token);let edges=edges_result?;
 let vertices_ref=&vertices;let edges_ref=&edges;
 let checked=with_references(old,new,vertices_ref,edges_ref,full,partial,present,v_targets,e_targets,token);checked?;Ok(())
}
/// 仅完整Producer成功后共同取得三初始化片，绑定最终newSource并独立检查。
/// 片/视图/Loan在返回前结束，无freeze、自引用owner或悬垂发布。
fn with_references(old:&DirectedGraphSource<'_>,new:&DirectedGraphSource<'_>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,full:&F<'_,'_,'_>,partial:&P<'_,'_,'_,'_>,present:&mut BudgetedBuffer<'_,u8,Building>,v_targets:&mut BudgetedBuffer<'_,u64,Building>,e_targets:&mut BudgetedBuffer<'_,u64,Building>,token:CancellationToken<'_>)->Result<()>{
 let mut present_loan=present.loan();let mut v_loan=v_targets.loan();let mut e_loan=e_targets.loan();
 let built=cosmos_graph_producer::build_directed_reference_columns(old,new,vertices,edges,full,partial,&mut present_loan,&mut v_loan,&mut e_loan,token);built?;
 let present_slice=present_loan.as_slice();let v_slice=v_loan.as_slice();let e_slice=e_loan.as_slice();
 let full_result=F::from_source(new,e_slice,token);let new_full=full_result?;
 let partial_result=P::from_source(new,present_slice,v_slice,token);let new_partial=partial_result?;
 let new_full_ref=&new_full;let new_partial_ref=&new_partial;
 let checked=cosmos_graph_checker::check_directed_reference_columns_renumbering(old,new,vertices,edges,full,new_full_ref,partial,new_partial_ref,token);checked?;Ok(())
}

/// 单列真实完整字节；转换及乘法受检，O(1)，无申请或输入写入。
fn column_bytes64(column:&[u64])->Result<u64>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let len=column.len();let element_size=core::mem::size_of::<u64>();
    let mut checked=checked_usize_to_u64(len);let mut numeric=checked.ok_or(size_error);let count=numeric?;
    checked=checked_usize_to_u64(element_size);numeric=checked.ok_or(size_error);let element_bytes=numeric?;
    checked=checked_mul(count,element_bytes);numeric=checked.ok_or(size_error);numeric
}
/// 单列真实完整字节；转换及乘法受检，O(1)，无申请或输入写入。
fn column_bytes8(column:&[u8])->Result<u64>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let len=column.len();let element_size=core::mem::size_of::<u8>();
    let mut checked=checked_usize_to_u64(len);let mut numeric=checked.ok_or(size_error);let count=numeric?;
    checked=checked_usize_to_u64(element_size);numeric=checked.ok_or(size_error);let element_bytes=numeric?;
    checked=checked_mul(count,element_bytes);numeric=checked.ok_or(size_error);numeric
}

/// seal失败外Err，已有业务错误保持；仅成功业务最后观察同token，再取快照。
pub(super) fn finish(business:Result<()>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<Outcome>{
    let sealed=ledger.seal();sealed?;
    let final_result=match business{Err(business_error)=>Err(business_error),Ok(())=>{let observed=observe(token);match observed{Ok(())=>Ok(()),Err(cancelled)=>Err(cancelled)}}};
    let snapshot=ledger.snapshot();let outcome=(final_result,snapshot);Ok(outcome)
}
/// 宿主独立的实际取消入口；同G受支配子链，完整父H13单计，O(1)/无申请。
fn observe(token:CancellationToken<'_>)->Result<()>{let cancelled=token.is_cancelled();if cancelled{Err(Error::new(ErrorCode::Cancelled))}else{Ok(())}}
