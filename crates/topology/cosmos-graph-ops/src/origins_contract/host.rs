use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_add,checked_mul,checked_sub,checked_usize_to_u64};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind,OriginalSourceKind,VertexOriginsView as OV,EdgeOriginsView as OE};
use cosmos_index::{Domain,check_permutation,PermutationView};
use cosmos_memory::{BufferLayout,Building,bitmap_storage_bytes};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot};
use super::{host_cost,arithmetic::size};
pub(super) type Plan=(BufferLayout<u64>,BufferLayout<u64>,BufferLayout<u8>,BufferLayout<u64>,BufferLayout<u64>,BufferLayout<u64>,BufferLayout<u64>);
pub(super) type Outcome=(Result<()>,LedgerSnapshot);
/// 十输入非空完整范围及独立state须互不重叠；真实B/D/E受检规划及七owner。
/// 入口取消；外层规划失败无伪ledger/快照。run实际释放后才seal，seal优先，
/// 原业务Err保持，仅成功最后取消。O(n+m+LV+LE)/O(1)控制，动态D固定；
/// 不修改输入/回调/发布，不以源码控制费冒机器栈。
pub(super) fn origins_round_trip(old_n:u64,new_n:u64,original_count:u64,old_sources:&[u64],old_targets:&[u64],new_sources:&[u64],new_targets:&[u64],p_v:&[u64],p_e:&[u64],old_v_offsets:&[u64],old_v_targets:&[u64],old_e_offsets:&[u64],old_e_targets:&[u64],reserve_shortfall:u64,state:&CancellationState)->Result<Outcome>{
 let token=state.token();let observed=observe(token);observed?;
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=borrowed_bytes(old_sources,old_targets,new_sources,new_targets,p_v,p_e,old_v_offsets,old_v_targets,old_e_offsets,old_e_targets);let borrowed=numeric?;
 let mut length=old_sources.len();let mut checked=checked_usize_to_u64(length);numeric=checked.ok_or(size_error);let m=numeric?;
 length=old_v_targets.len();checked=checked_usize_to_u64(length);numeric=checked.ok_or(size_error);let lv=numeric?;
 length=old_e_targets.len();checked=checked_usize_to_u64(length);numeric=checked.ok_or(size_error);let le=numeric?;
 let planned=workspace_plan(old_n,m,lv,le);let plan=planned?;let(v,e,bits,vo,vt,eo,et)=plan;
 numeric=host_cost::host_control_cost();let control=numeric?;
 let dv=v.allocation_bytes();let de=e.allocation_bytes();let db=bits.allocation_bytes();let dvo=vo.allocation_bytes();let dvt=vt.allocation_bytes();let deo=eo.allocation_bytes();let det=et.allocation_bytes();
 checked=checked_add(dv,de);numeric=checked.ok_or(size_error);let mut payload=numeric?;
 checked=checked_add(payload,db);numeric=checked.ok_or(size_error);payload=numeric?;
 checked=checked_add(payload,dvo);numeric=checked.ok_or(size_error);payload=numeric?;
 checked=checked_add(payload,dvt);numeric=checked.ok_or(size_error);payload=numeric?;
 checked=checked_add(payload,deo);numeric=checked.ok_or(size_error);payload=numeric?;
 checked=checked_add(payload,det);numeric=checked.ok_or(size_error);payload=numeric?;
 checked=checked_add(borrowed,control);numeric=checked.ok_or(size_error);let subtotal=numeric?;
 checked=checked_add(subtotal,payload);numeric=checked.ok_or(size_error);let limit=numeric?;
 checked=checked_sub(limit,reserve_shortfall);numeric=checked.ok_or(size_error);let reserved=numeric?;
 let created=ResourceLedger::new(borrowed,control,reserved,limit);let ledger=created?;let ledger_ref=&ledger;
 let business=run(old_n,new_n,original_count,old_sources,old_targets,new_sources,new_targets,p_v,p_e,old_v_offsets,old_v_targets,old_e_offsets,old_e_targets,v,e,bits,vo,vt,eo,et,ledger_ref,token);
 let finished=finish(business,ledger_ref,token);finished
}
/// 十完整实际片及独立state本体全计B，空范围0；不按逻辑尺寸截短或建片表。
pub(super) fn borrowed_bytes(old_sources:&[u64],old_targets:&[u64],new_sources:&[u64],new_targets:&[u64],p_v:&[u64],p_e:&[u64],old_v_offsets:&[u64],old_v_targets:&[u64],old_e_offsets:&[u64],old_e_targets:&[u64])->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let mut total=0;let mut numeric;let mut item;let mut checked;
 numeric=column_bytes(old_sources);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes(old_targets);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes(new_sources);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes(new_targets);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes(p_v);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes(p_e);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes(old_v_offsets);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes(old_v_targets);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes(old_e_offsets);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 numeric=column_bytes(old_e_targets);item=numeric?;checked=checked_add(total,item);numeric=checked.ok_or(size_error);total=numeric?;
 checked=const{size::<CancellationState>()};numeric=checked.ok_or(size_error);item=numeric?;
 checked=checked_add(total,item);numeric=checked.ok_or(size_error);numeric
}
/// 实际完整片len乘真实元素尺寸，受检转换/乘法，O(1)/无申请或写入。
fn column_bytes(column:&[u64])->Result<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let len=column.len();let element_size=core::mem::size_of::<u64>();
 let mut checked=checked_usize_to_u64(len);let mut numeric=checked.ok_or(size_error);let count=numeric?;
 checked=checked_usize_to_u64(element_size);numeric=checked.ok_or(size_error);let element_bytes=numeric?;
 checked=checked_mul(count,element_bytes);numeric=checked.ok_or(size_error);numeric
}
/// 七Layout容量n/m/ceil(max(n,m)/8)/n+1/LV/m+1/LE，出现数不取R域长。
/// 所有转换受检；空图两个offset仍各1，失败无owner，O(1)/无申请。
pub(super) fn workspace_plan(n:u64,m:u64,lv:u64,le:u64)->Result<Plan>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let larger=n>m;let bits=if larger{n}else{m};
 let mut checked=checked_add(n,1);let mut numeric=checked.ok_or(size_error);let n_plus=numeric?;
 checked=checked_add(m,1);numeric=checked.ok_or(size_error);let m_plus=numeric?;
 let mut wide=BufferLayout::<u64>::for_capacity(n);let v=wide?;wide=BufferLayout::<u64>::for_capacity(m);let e=wide?;
 let bytes_result=bitmap_storage_bytes(bits);let bytes=bytes_result?;checked=checked_usize_to_u64(bytes);numeric=checked.ok_or(size_error);let capacity8=numeric?;
 let narrow=BufferLayout::<u8>::for_capacity(capacity8);let marks=narrow?;
 wide=BufferLayout::<u64>::for_capacity(n_plus);let vo=wide?;wide=BufferLayout::<u64>::for_capacity(lv);let vt=wide?;
 wide=BufferLayout::<u64>::for_capacity(m_plus);let eo=wide?;wide=BufferLayout::<u64>::for_capacity(le);let et=wide?;
 let plan=(v,e,marks,vo,vt,eo,et);Ok(plan)
}
/// 先完整Source/旧关系，再依次真实取得七owner；中途Err用RAII实际归还后退账。
/// 内层所有Loan/view结束后，严格逆序显式drop。R是本体逻辑声明，未虚造载荷。
pub(super) fn run(old_n:u64,new_n:u64,original_count:u64,old_sources:&[u64],old_targets:&[u64],new_sources:&[u64],new_targets:&[u64],p_v:&[u64],p_e:&[u64],old_v_offsets:&[u64],old_v_targets:&[u64],old_e_offsets:&[u64],old_e_targets:&[u64],v:BufferLayout<u64>,e:BufferLayout<u64>,bits:BufferLayout<u8>,vo_layout:BufferLayout<u64>,vt_layout:BufferLayout<u64>,eo_layout:BufferLayout<u64>,et_layout:BufferLayout<u64>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<()>{
 let old_result=DirectedGraphSource::new(old_n,old_sources,old_targets,token);let old=old_result?;
 let new_result=DirectedGraphSource::new(new_n,new_sources,new_targets,token);let new=new_result?;
 let old_ref=&old;let new_ref=&new;let originals=Domain::<OriginalSourceKind>::new(original_count);let originals_ref=&originals;
 let ov_result=OV::from_source(old_ref,originals_ref,old_v_offsets,old_v_targets,token);let ov=ov_result?;
 let oe_result=OE::from_source(old_ref,originals_ref,old_e_offsets,old_e_targets,token);let oe=oe_result?;let ov_ref=&ov;let oe_ref=&oe;
 let mut allocated64=BudgetedBuffer::try_allocate(ledger,v);let mut qv=allocated64?;
 allocated64=BudgetedBuffer::try_allocate(ledger,e);let mut qe=allocated64?;
 let allocated8=BudgetedBuffer::try_allocate(ledger,bits);let mut marks=allocated8?;
 allocated64=BudgetedBuffer::try_allocate(ledger,vo_layout);let mut vo=allocated64?;
 allocated64=BudgetedBuffer::try_allocate(ledger,vt_layout);let mut vt=allocated64?;
 allocated64=BudgetedBuffer::try_allocate(ledger,eo_layout);let mut eo=allocated64?;
 allocated64=BudgetedBuffer::try_allocate(ledger,et_layout);let mut et=allocated64?;
 let business=with_maps(old_ref,new_ref,p_v,p_e,originals_ref,ov_ref,oe_ref,&mut qv,&mut qe,&mut marks,&mut vo,&mut vt,&mut eo,&mut et,token);
 core::mem::drop(et);core::mem::drop(eo);core::mem::drop(vt);core::mem::drop(vo);core::mem::drop(marks);core::mem::drop(qe);core::mem::drop(qv);business
}
/// 两q/map全程同时活跃；同位图两次重新loan并完整prepare/reset，不继承标记。
fn with_maps(old:&DirectedGraphSource<'_>,new:&DirectedGraphSource<'_>,p_v:&[u64],p_e:&[u64],originals:&Domain<OriginalSourceKind>,ov:&OV<'_,'_,'_,'_>,oe:&OE<'_,'_,'_,'_>,qv_owner:&mut BudgetedBuffer<'_,u64,Building>,qe_owner:&mut BudgetedBuffer<'_,u64,Building>,marks:&mut BudgetedBuffer<'_,u8,Building>,vo:&mut BudgetedBuffer<'_,u64,Building>,vt:&mut BudgetedBuffer<'_,u64,Building>,eo:&mut BudgetedBuffer<'_,u64,Building>,et:&mut BudgetedBuffer<'_,u64,Building>,token:CancellationToken<'_>)->Result<()>{
 let old_v=old.vertex_domain();let new_v=new.vertex_domain();let old_e=old.edge_domain();let new_e=new.edge_domain();
 let mut qv=qv_owner.loan();let mut qe=qe_owner.loan();
 let vertex_marks=marks.loan();let vertices_result=check_permutation(old_v,new_v,p_v,&mut qv,vertex_marks,token);let vertices=vertices_result?;
 let edge_marks=marks.loan();let edges_result=check_permutation(old_e,new_e,p_e,&mut qe,edge_marks,token);let edges=edges_result?;
 let vertices_ref=&vertices;let edges_ref=&edges;
 let checked=with_origins(old,new,vertices_ref,edges_ref,originals,ov,oe,vo,vt,eo,et,token);checked?;Ok(())
}
/// 四Loan完整构造后只读初始化片，绑定最终newSource与同R，再真独立Checker。
/// 返回前所有新view/片/Loan结束；不freeze、不拼私有字段、不返回自引用关系。
fn with_origins(old:&DirectedGraphSource<'_>,new:&DirectedGraphSource<'_>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,originals:&Domain<OriginalSourceKind>,ov:&OV<'_,'_,'_,'_>,oe:&OE<'_,'_,'_,'_>,vo:&mut BudgetedBuffer<'_,u64,Building>,vt:&mut BudgetedBuffer<'_,u64,Building>,eo:&mut BudgetedBuffer<'_,u64,Building>,et:&mut BudgetedBuffer<'_,u64,Building>,token:CancellationToken<'_>)->Result<()>{
 let mut vo_loan=vo.loan();let mut vt_loan=vt.loan();let mut eo_loan=eo.loan();let mut et_loan=et.loan();
 let built=cosmos_graph_producer::build_directed_origins(old,new,vertices,edges,originals,ov,oe,&mut vo_loan,&mut vt_loan,&mut eo_loan,&mut et_loan,token);built?;
 let vo_slice=vo_loan.as_slice();let vt_slice=vt_loan.as_slice();let eo_slice=eo_loan.as_slice();let et_slice=et_loan.as_slice();
 let ov_result=OV::from_source(new,originals,vo_slice,vt_slice,token);let new_ov=ov_result?;
 let oe_result=OE::from_source(new,originals,eo_slice,et_slice,token);let new_oe=oe_result?;let new_ov_ref=&new_ov;let new_oe_ref=&new_oe;
 let checked=cosmos_graph_checker::check_directed_origins_renumbering(old,new,vertices,edges,originals,ov,new_ov_ref,oe,new_oe_ref,token);checked?;Ok(())
}
/// 实际回收后seal；seal失败外Err，业务错保持，只有成功末取消，再取真实快照。
pub(super) fn finish(business:Result<()>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<Outcome>{
 let sealed=ledger.seal();sealed?;
 let final_result=match business{Err(business_error)=>Err(business_error),Ok(())=>{let observed=observe(token);match observed{Ok(())=>Ok(()),Err(cancelled)=>Err(cancelled)}}};
 let snapshot=ledger.snapshot();let outcome=(final_result,snapshot);Ok(outcome)
}
/// 同体私有取消观察；H12完整计，不扩其他私有入口权限；O(1)/无申请。
fn observe(token:CancellationToken<'_>)->Result<()>{let cancelled=token.is_cancelled();if cancelled{Err(Error::new(ErrorCode::Cancelled))}else{Ok(())}}
