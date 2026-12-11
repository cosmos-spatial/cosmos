use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_add,checked_mul,checked_sub,checked_usize_to_u64};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind};
use cosmos_index::{Domain,check_permutation};
use cosmos_memory::{BufferLayout,Building,LoanBuffer,bitmap_storage_bytes};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot};
use super::{host_cost,arithmetic::size};
pub(super) type Plan=(BufferLayout<u64>,BufferLayout<u64>,BufferLayout<u8>);
pub(super) type Outcome=(Result<()>,LedgerSnapshot);

/// 四个互不重叠的实际完整 u64 输入片与独立 state 计 B，五真实块计 D。
/// 入口先取消；所有规划与 B+E+D、R=L-shortfall 均受检。run 完整释放后
/// seal，原业务错保持，仅成功最后取消。O(n+m)，控制 E、载荷 D；
/// 不写输入、不发布、不作机器栈承诺，输入范围分离是本资源宿主前件。
pub(super) fn endpoints_round_trip(n:u64,old_sources:&[u64],old_targets:&[u64],p_v:&[u64],p_e:&[u64],reserve_shortfall:u64,state:&CancellationState)->Result<Outcome>{
 let token=state.token();let observed=observe(token);observed?;
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=borrowed_bytes(old_sources,old_targets,p_v,p_e);let borrowed=numeric?;
 let source_len=old_sources.len();let mut checked=checked_usize_to_u64(source_len);numeric=checked.ok_or(size_error);let m=numeric?;
 let planned=workspace_plan(n,m);let plan=planned?;let(v_layout,e_layout,marks_layout)=plan;
 numeric=host_cost::host_control_cost();let control=numeric?;
 let dv=v_layout.allocation_bytes();let de=e_layout.allocation_bytes();let db=marks_layout.allocation_bytes();
 checked=checked_mul(de,3);numeric=checked.ok_or(size_error);let three_e=numeric?;
 checked=checked_add(dv,three_e);numeric=checked.ok_or(size_error);let mut payload=numeric?;
 checked=checked_add(payload,db);numeric=checked.ok_or(size_error);payload=numeric?;
 checked=checked_add(borrowed,control);numeric=checked.ok_or(size_error);let subtotal=numeric?;
 checked=checked_add(subtotal,payload);numeric=checked.ok_or(size_error);let limit=numeric?;
 checked=checked_sub(limit,reserve_shortfall);numeric=checked.ok_or(size_error);let reserved=numeric?;
 let created=ResourceLedger::new(borrowed,control,reserved,limit);let ledger=created?;let ledger_ref=&ledger;
 let business=run(n,old_sources,old_targets,p_v,p_e,v_layout,e_layout,marks_layout,ledger_ref,token);
 let finished=finish(business,ledger_ref,token);finished
}
/// 完整输入尾部与 state 本体均计费；不建立运行期切片表，O(1)，无申请。
pub(super) fn borrowed_bytes(old_sources:&[u64],old_targets:&[u64],p_v:&[u64],p_e:&[u64])->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let mut total=0;let mut item;let mut checked;let mut numeric;
 numeric=column_bytes64(old_sources);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes64(old_targets);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes64(p_v);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes64(p_e);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 checked=const{size::<CancellationState>()};numeric=checked.ok_or(size_error);item=numeric?;
 checked=checked_add(total,item);numeric=checked.ok_or(size_error);numeric
}
/// 单列实际完整字节；换算、乘法均受检，O(1)，不修改输入或申请。
fn column_bytes64(column:&[u64])->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let len=column.len();let element_size=core::mem::size_of::<u64>();
 let mut checked=checked_usize_to_u64(len);let mut numeric=checked.ok_or(size_error);let count=numeric?;
 checked=checked_usize_to_u64(element_size);numeric=checked.ok_or(size_error);let element_bytes=numeric?;
 checked=checked_mul(count,element_bytes);numeric=checked.ok_or(size_error);numeric
}
/// 三真实 Layout；位图按 max(n,m) 规划，返回转换/布局错误，O(1)，无申请。
pub(super) fn workspace_plan(n:u64,m:u64)->Result<Plan>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let larger=n>m;let bits=if larger{n}else{m};
 let mut wide=BufferLayout::<u64>::for_capacity(n);let v=wide?;
 wide=BufferLayout::<u64>::for_capacity(m);let e=wide?;
 let bytes_result=bitmap_storage_bytes(bits);let bytes=bytes_result?;
 let checked=checked_usize_to_u64(bytes);let numeric=checked.ok_or(size_error);let capacity8=numeric?;
 let narrow=BufferLayout::<u8>::for_capacity(capacity8);let marks=narrow?;
 let plan=(v,e,marks);Ok(plan)
}
/// 旧 Source 完整成功后才依次申请 qV/qE/marks/sources/targets。
/// 申请中途错误由真实 RAII 释放；业务完成后借用全部结束再逆序 drop。
/// 实际存储归还后 Runtime 才退账；O(n+m)，无输入写入或额外申请。
pub(super) fn run(n:u64,old_sources:&[u64],old_targets:&[u64],p_v:&[u64],p_e:&[u64],v_layout:BufferLayout<u64>,e_layout:BufferLayout<u64>,marks_layout:BufferLayout<u8>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<()>{
 let old_result=DirectedGraphSource::new(n,old_sources,old_targets,token);let old=old_result?;let old_ref=&old;
 let mut allocated64=BudgetedBuffer::try_allocate(ledger,v_layout);let mut q_v=allocated64?;
 allocated64=BudgetedBuffer::try_allocate(ledger,e_layout);let mut q_e=allocated64?;
 let allocated8=BudgetedBuffer::try_allocate(ledger,marks_layout);let mut marks=allocated8?;
 allocated64=BudgetedBuffer::try_allocate(ledger,e_layout);let mut sources=allocated64?;
 allocated64=BudgetedBuffer::try_allocate(ledger,e_layout);let mut targets=allocated64?;
 let business=construct_and_check(old_ref,p_v,p_e,&mut q_v,&mut q_e,&mut marks,&mut sources,&mut targets,token);
 core::mem::drop(targets);core::mem::drop(sources);core::mem::drop(marks);core::mem::drop(q_e);core::mem::drop(q_v);business
}
/// 完整生成才借两片建最终 Source；临时借用已结束，同 owner 进入最终重检。
/// 最终 Source 借片、片借 Loan、Loan 借 owner，返回前全部结束；不发布。
fn construct_and_check(old:&DirectedGraphSource<'_>,p_v:&[u64],p_e:&[u64],q_v_owner:&mut BudgetedBuffer<'_,u64,Building>,q_e_owner:&mut BudgetedBuffer<'_,u64,Building>,marks_owner:&mut BudgetedBuffer<'_,u8,Building>,sources_owner:&mut BudgetedBuffer<'_,u64,Building>,targets_owner:&mut BudgetedBuffer<'_,u64,Building>,token:CancellationToken<'_>)->Result<()>{
 let mut source_loan=sources_owner.loan();let mut target_loan=targets_owner.loan();
 let built=generate(old,p_v,p_e,q_v_owner,q_e_owner,marks_owner,&mut source_loan,&mut target_loan,token);built?;
 let source_slice=source_loan.as_slice();let target_slice=target_loan.as_slice();let old_v=old.vertex_domain();let n=old_v.len();
 let new_result=DirectedGraphSource::new(n,source_slice,target_slice,token);let new=new_result?;let new_ref=&new;
 let checked=final_check(old,new_ref,p_v,p_e,q_v_owner,q_e_owner,marks_owner,token);checked?;Ok(())
}
/// 第一轮真实临时双域/两完整 map；作用域封闭临时身份和 q Loan。
/// 两 map 同时保活才生成，位图两次完整 prepare/reset；O(n+m)，无申请。
pub(super) fn generate(old:&DirectedGraphSource<'_>,p_v:&[u64],p_e:&[u64],q_v_owner:&mut BudgetedBuffer<'_,u64,Building>,q_e_owner:&mut BudgetedBuffer<'_,u64,Building>,marks_owner:&mut BudgetedBuffer<'_,u8,Building>,sources:&mut LoanBuffer<'_,u64>,targets:&mut LoanBuffer<'_,u64>,token:CancellationToken<'_>)->Result<()>{
 let old_v=old.vertex_domain();let old_e=old.edge_domain();let n=old_v.len();let m=old_e.len();
 let temporary_v=Domain::<VertexKind>::new(n);let temporary_e=Domain::<EdgeKind>::new(m);let temporary_v_ref=&temporary_v;let temporary_e_ref=&temporary_e;
 let mut q_v=q_v_owner.loan();let mut q_e=q_e_owner.loan();
 let vertex_marks=marks_owner.loan();let vertices_result=check_permutation(old_v,temporary_v_ref,p_v,&mut q_v,vertex_marks,token);let vertices=vertices_result?;
 let edge_marks=marks_owner.loan();let edges_result=check_permutation(old_e,temporary_e_ref,p_e,&mut q_e,edge_marks,token);let edges=edges_result?;
 let vertices_ref=&vertices;let edges_ref=&edges;
 let built=cosmos_graph_producer::build_directed_renumbered_endpoints(old,temporary_v_ref,temporary_e_ref,vertices_ref,edges_ref,sources,targets,token);built?;Ok(())
}
/// 第二轮重借同 q/位图；在最终真域重新初始化逆表和重置标记，不重绑。
/// 仅最终真域 map 供独立09B旧边序保持检查；失败不交最终成功，O(n+m)。
pub(super) fn final_check(old:&DirectedGraphSource<'_>,new:&DirectedGraphSource<'_>,p_v:&[u64],p_e:&[u64],q_v_owner:&mut BudgetedBuffer<'_,u64,Building>,q_e_owner:&mut BudgetedBuffer<'_,u64,Building>,marks_owner:&mut BudgetedBuffer<'_,u8,Building>,token:CancellationToken<'_>)->Result<()>{
 let old_v=old.vertex_domain();let new_v=new.vertex_domain();let old_e=old.edge_domain();let new_e=new.edge_domain();
 let mut q_v=q_v_owner.loan();let mut q_e=q_e_owner.loan();
 let vertex_marks=marks_owner.loan();let vertices_result=check_permutation(old_v,new_v,p_v,&mut q_v,vertex_marks,token);let vertices=vertices_result?;
 let edge_marks=marks_owner.loan();let edges_result=check_permutation(old_e,new_e,p_e,&mut q_e,edge_marks,token);let edges=edges_result?;
 let vertices_ref=&vertices;let edges_ref=&edges;
 let checked=cosmos_graph_checker::check_directed_endpoint_renumbering(old,new,vertices_ref,edges_ref,token);checked?;Ok(())
}
/// seal 优先；已有业务 Err 不被迟到取消覆盖，只有成功最后观察同 token。
/// 之后仅不可失败快照/组装；O(1)，不申请或伪造清理完成。
pub(super) fn finish(business:Result<()>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<Outcome>{
 let sealed=ledger.seal();sealed?;
 let final_result=match business{Err(business_error)=>Err(business_error),Ok(())=>{let observed=observe(token);match observed{Ok(())=>Ok(()),Err(cancelled)=>Err(cancelled)}}};
 let snapshot=ledger.snapshot();let outcome=(final_result,snapshot);Ok(outcome)
}
/// 宿主独立取消入口，完整父另计；O(1)，无申请或共享写。
fn observe(token:CancellationToken<'_>)->Result<()>{let cancelled=token.is_cancelled();if cancelled{Err(Error::new(ErrorCode::Cancelled))}else{Ok(())}}
