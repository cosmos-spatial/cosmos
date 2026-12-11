use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_add,checked_mul,checked_sub,checked_usize_to_u64};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind,VertexU64PropertyView as FV,PartialVertexU64PropertyView as PV,EdgeU64PropertyView as FE,PartialEdgeU64PropertyView as PE};
use cosmos_index::{check_permutation,PermutationView};
use cosmos_memory::{BufferLayout,Building,bitmap_storage_bytes};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot};
use super::{host_cost,arithmetic::size};
pub(super) type Plan=(BufferLayout<u64>,BufferLayout<u64>,BufferLayout<u8>,BufferLayout<u8>,BufferLayout<u8>);
pub(super) type Outcome=(Result<()>,LedgerSnapshot);

/// 十个u64片/两个u8片及独立state完整范围计B，五真实Layout计九owner载荷D。
/// 十二非空范围及state须分离；入口取消后全部受检规划。new失败无伪账目。
/// run退出释放全部后seal，保已有业务Err，仅成功末取消；O(n+m)、动态D固定，
/// 无输入修改/回调/发布，源码控制费用不代表机器栈。
pub(super) fn columns_round_trip(old_n:u64,new_n:u64,old_sources:&[u64],old_targets:&[u64],new_sources:&[u64],new_targets:&[u64],p_v:&[u64],p_e:&[u64],old_vertex_full:&[u64],old_vertex_partial_values:&[u64],old_edge_full:&[u64],old_edge_partial_values:&[u64],old_vertex_present:&[u8],old_edge_present:&[u8],reserve_shortfall:u64,state:&CancellationState)->Result<Outcome>{
    let token=state.token();let observed=observe(token);observed?;
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric=borrowed_bytes(old_sources,old_targets,new_sources,new_targets,p_v,p_e,old_vertex_full,old_vertex_partial_values,old_edge_full,old_edge_partial_values,old_vertex_present,old_edge_present);let borrowed=numeric?;
    let source_len=old_sources.len();let mut checked=checked_usize_to_u64(source_len);numeric=checked.ok_or(size_error);let m=numeric?;
    let planned=workspace_plan(old_n,m);let plan=planned?;
    let (v_layout,e_layout,marks_layout,v_present_layout,e_present_layout)=plan;
    numeric=host_cost::host_control_cost();let control=numeric?;
    let dv=v_layout.allocation_bytes();let de=e_layout.allocation_bytes();let db=marks_layout.allocation_bytes();
    let dv8=v_present_layout.allocation_bytes();let de8=e_present_layout.allocation_bytes();
    checked=checked_mul(dv,3);numeric=checked.ok_or(size_error);let three_v=numeric?;
    checked=checked_mul(de,3);numeric=checked.ok_or(size_error);let three_e=numeric?;
    checked=checked_add(three_v,three_e);numeric=checked.ok_or(size_error);let mut payload=numeric?;
    checked=checked_add(payload,db);numeric=checked.ok_or(size_error);payload=numeric?;
    checked=checked_add(payload,dv8);numeric=checked.ok_or(size_error);payload=numeric?;
    checked=checked_add(payload,de8);numeric=checked.ok_or(size_error);payload=numeric?;
    checked=checked_add(borrowed,control);numeric=checked.ok_or(size_error);let subtotal=numeric?;
    checked=checked_add(subtotal,payload);numeric=checked.ok_or(size_error);let limit=numeric?;
    checked=checked_sub(limit,reserve_shortfall);numeric=checked.ok_or(size_error);let reserved=numeric?;
    let created=ResourceLedger::new(borrowed,control,reserved,limit);let ledger=created?;let ledger_ref=&ledger;
    let business=run(old_n,new_n,old_sources,old_targets,new_sources,new_targets,p_v,p_e,old_vertex_full,old_vertex_partial_values,old_edge_full,old_edge_partial_values,old_vertex_present,old_edge_present,v_layout,e_layout,marks_layout,v_present_layout,e_present_layout,ledger_ref,token);
    let finished=finish(business,ledger_ref,token);finished
}

/// 各输入实际完整尾部及CancellationState本体计入；不建立临时片表。
pub(super) fn borrowed_bytes(old_sources:&[u64],old_targets:&[u64],new_sources:&[u64],new_targets:&[u64],p_v:&[u64],p_e:&[u64],old_vertex_full:&[u64],old_vertex_partial_values:&[u64],old_edge_full:&[u64],old_edge_partial_values:&[u64],old_vertex_present:&[u8],old_edge_present:&[u8])->Result<u64>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut total=0;let mut numeric;let mut item;let mut checked;
    numeric=column_bytes64(old_sources);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
    numeric=column_bytes64(old_targets);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
    numeric=column_bytes64(new_sources);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
    numeric=column_bytes64(new_targets);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
    numeric=column_bytes64(p_v);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
    numeric=column_bytes64(p_e);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
    numeric=column_bytes64(old_vertex_full);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
    numeric=column_bytes64(old_vertex_partial_values);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
    numeric=column_bytes64(old_edge_full);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
    numeric=column_bytes64(old_edge_partial_values);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
    numeric=column_bytes8(old_vertex_present);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
    numeric=column_bytes8(old_edge_present);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;

    checked=const{size::<CancellationState>()};numeric=checked.ok_or(size_error);item=numeric?;
    checked=checked_add(total,item);numeric=checked.ok_or(size_error);numeric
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
/// 位图max(n,m)字节容量，五Layout真实取得；所有转换/失败原样传播。
pub(super) fn workspace_plan(n:u64,m:u64)->Result<Plan>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let larger=n>m;let bits=if larger{n}else{m};
    let mut wide=BufferLayout::<u64>::for_capacity(n);let v=wide?;
    wide=BufferLayout::<u64>::for_capacity(m);let e=wide?;
    let bytes_result=bitmap_storage_bytes(bits);let bytes=bytes_result?;
    let checked=checked_usize_to_u64(bytes);let numeric=checked.ok_or(size_error);let capacity8=numeric?;
    let mut narrow=BufferLayout::<u8>::for_capacity(capacity8);let marks=narrow?;
    narrow=BufferLayout::<u8>::for_capacity(n);let v_present=narrow?;
    narrow=BufferLayout::<u8>::for_capacity(m);let e_present=narrow?;
    let plan=(v,e,marks,v_present,e_present);Ok(plan)
}

/// Source及旧四view先成功；九owner逐次申请，失败RAII真实归还后退账。
/// with_maps全部借用结束才按逆序显式drop，已有业务错也走同一完整清理。
pub(super) fn run(old_n:u64,new_n:u64,old_sources:&[u64],old_targets:&[u64],new_sources:&[u64],new_targets:&[u64],p_v:&[u64],p_e:&[u64],old_vertex_full:&[u64],old_vertex_partial_values:&[u64],old_edge_full:&[u64],old_edge_partial_values:&[u64],old_vertex_present:&[u8],old_edge_present:&[u8],v_layout:BufferLayout<u64>,e_layout:BufferLayout<u64>,marks_layout:BufferLayout<u8>,v_present_layout:BufferLayout<u8>,e_present_layout:BufferLayout<u8>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<()>{
    let old_result=DirectedGraphSource::new(old_n,old_sources,old_targets,token);let old=old_result?;
    let new_result=DirectedGraphSource::new(new_n,new_sources,new_targets,token);let new=new_result?;
    let old_ref=&old;let new_ref=&new;
    let vf_result=FV::from_source(old_ref,old_vertex_full,token);let vf=vf_result?;
    let vp_result=PV::from_source(old_ref,old_vertex_present,old_vertex_partial_values,token);let vp=vp_result?;
    let ef_result=FE::from_source(old_ref,old_edge_full,token);let ef=ef_result?;
    let ep_result=PE::from_source(old_ref,old_edge_present,old_edge_partial_values,token);let ep=ep_result?;
    let vf_ref=&vf;let vp_ref=&vp;let ef_ref=&ef;let ep_ref=&ep;
    let mut allocated64=BudgetedBuffer::try_allocate(ledger,v_layout);let mut q_v=allocated64?;
    allocated64=BudgetedBuffer::try_allocate(ledger,e_layout);let mut q_e=allocated64?;
    let mut allocated8=BudgetedBuffer::try_allocate(ledger,marks_layout);let mut marks=allocated8?;
    allocated64=BudgetedBuffer::try_allocate(ledger,v_layout);let mut vertex_full=allocated64?;
    allocated64=BudgetedBuffer::try_allocate(ledger,v_layout);let mut vertex_partial=allocated64?;
    allocated64=BudgetedBuffer::try_allocate(ledger,e_layout);let mut edge_full=allocated64?;
    allocated64=BudgetedBuffer::try_allocate(ledger,e_layout);let mut edge_partial=allocated64?;
    allocated8=BudgetedBuffer::try_allocate(ledger,v_present_layout);let mut vertex_present=allocated8?;
    allocated8=BudgetedBuffer::try_allocate(ledger,e_present_layout);let mut edge_present=allocated8?;
    let business=with_maps(old_ref,new_ref,p_v,p_e,vf_ref,vp_ref,ef_ref,ep_ref,&mut q_v,&mut q_e,&mut marks,
        &mut vertex_full,&mut vertex_partial,&mut edge_full,&mut edge_partial,&mut vertex_present,&mut edge_present,token);
    core::mem::drop(edge_present);core::mem::drop(vertex_present);core::mem::drop(edge_partial);core::mem::drop(edge_full);
    core::mem::drop(vertex_partial);core::mem::drop(vertex_full);core::mem::drop(marks);core::mem::drop(q_e);core::mem::drop(q_v);business
}

/// 两q/map同时保活；同一位图两次重新loan，各次完整prepare/reset，不继承标记。
fn with_maps(old:&DirectedGraphSource<'_>,new:&DirectedGraphSource<'_>,p_v:&[u64],p_e:&[u64],
    vf:&FV<'_,'_,'_>,vp:&PV<'_,'_,'_,'_>,ef:&FE<'_,'_,'_>,ep:&PE<'_,'_,'_,'_>,
    q_v_owner:&mut BudgetedBuffer<'_,u64,Building>,q_e_owner:&mut BudgetedBuffer<'_,u64,Building>,marks_owner:&mut BudgetedBuffer<'_,u8,Building>,
    vertex_full:&mut BudgetedBuffer<'_,u64,Building>,vertex_partial:&mut BudgetedBuffer<'_,u64,Building>,edge_full:&mut BudgetedBuffer<'_,u64,Building>,edge_partial:&mut BudgetedBuffer<'_,u64,Building>,vertex_present:&mut BudgetedBuffer<'_,u8,Building>,edge_present:&mut BudgetedBuffer<'_,u8,Building>,token:CancellationToken<'_>)->Result<()>{
    let old_v=old.vertex_domain();let new_v=new.vertex_domain();let old_e=old.edge_domain();let new_e=new.edge_domain();
    let mut q_v=q_v_owner.loan();let mut q_e=q_e_owner.loan();
    let vertex_marks=marks_owner.loan();let vertices_result=check_permutation(old_v,new_v,p_v,&mut q_v,vertex_marks,token);let vertices=vertices_result?;
    let edge_marks=marks_owner.loan();let edges_result=check_permutation(old_e,new_e,p_e,&mut q_e,edge_marks,token);let edges=edges_result?;
    let vertices_ref=&vertices;let edges_ref=&edges;
    let checked=with_columns(old,new,vertices_ref,edges_ref,vf,vp,ef,ep,vertex_full,vertex_partial,edge_full,edge_partial,vertex_present,edge_present,token);checked?;Ok(())
}

/// 六Loan构造后只读初始化片绑定最终newSource，独立Checker读取八真实view。
/// 所有view/片/Loan在返回前结束，不freeze、不拼私有字段或形成自引用owner。
fn with_columns(old:&DirectedGraphSource<'_>,new:&DirectedGraphSource<'_>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,
    vf:&FV<'_,'_,'_>,vp:&PV<'_,'_,'_,'_>,ef:&FE<'_,'_,'_>,ep:&PE<'_,'_,'_,'_>,
    vertex_full:&mut BudgetedBuffer<'_,u64,Building>,vertex_partial:&mut BudgetedBuffer<'_,u64,Building>,edge_full:&mut BudgetedBuffer<'_,u64,Building>,edge_partial:&mut BudgetedBuffer<'_,u64,Building>,vertex_present:&mut BudgetedBuffer<'_,u8,Building>,edge_present:&mut BudgetedBuffer<'_,u8,Building>,token:CancellationToken<'_>)->Result<()>{
    let mut vf_loan=vertex_full.loan();let mut vp_loan=vertex_partial.loan();let mut ef_loan=edge_full.loan();let mut ep_loan=edge_partial.loan();let mut vm_loan=vertex_present.loan();let mut em_loan=edge_present.loan();
    let built=cosmos_graph_producer::build_directed_u64_columns(old,new,vertices,edges,vf,vp,ef,ep,&mut vf_loan,&mut vm_loan,&mut vp_loan,&mut ef_loan,&mut em_loan,&mut ep_loan,token);built?;
    let vf_slice=vf_loan.as_slice();let vp_slice=vp_loan.as_slice();let ef_slice=ef_loan.as_slice();let ep_slice=ep_loan.as_slice();let vm_slice=vm_loan.as_slice();let em_slice=em_loan.as_slice();
    let vf_result=FV::from_source(new,vf_slice,token);let new_vf=vf_result?;
    let vp_result=PV::from_source(new,vm_slice,vp_slice,token);let new_vp=vp_result?;
    let ef_result=FE::from_source(new,ef_slice,token);let new_ef=ef_result?;
    let ep_result=PE::from_source(new,em_slice,ep_slice,token);let new_ep=ep_result?;
    let new_vf_ref=&new_vf;let new_vp_ref=&new_vp;let new_ef_ref=&new_ef;let new_ep_ref=&new_ep;
    let checked=cosmos_graph_checker::check_directed_u64_columns_renumbering(old,new,vertices,edges,vf,new_vf_ref,vp,new_vp_ref,ef,new_ef_ref,ep,new_ep_ref,token);checked?;Ok(())
}

/// seal失败外Err，已有业务错误保持；仅成功业务最后观察同token，再取快照。
pub(super) fn finish(business:Result<()>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<Outcome>{
    let sealed=ledger.seal();sealed?;
    let final_result=match business{Err(business_error)=>Err(business_error),Ok(())=>{let observed=observe(token);match observed{Ok(())=>Ok(()),Err(cancelled)=>Err(cancelled)}}};
    let snapshot=ledger.snapshot();let outcome=(final_result,snapshot);Ok(outcome)
}
/// 宿主独立的实际取消入口；同G受支配子链，完整父H13单计，O(1)/无申请。
fn observe(token:CancellationToken<'_>)->Result<()>{let cancelled=token.is_cancelled();if cancelled{Err(Error::new(ErrorCode::Cancelled))}else{Ok(())}}