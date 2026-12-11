use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::*;
use cosmos_graph_checker::PreparedDirectedRenumberedGraph;
use cosmos_index::Domain;
use cosmos_runtime::ResourceLedger;
use super::{inputs::borrowed_bytes,planning::{workspace_plan,dynamic_bound},cost::host_control_cost,finish::{Outcome,finish_outcome}};
pub fn observe(token:CancellationToken<'_>)->Result<()>{let cancelled=token.is_cancelled();if cancelled{let error=Error::new(ErrorCode::Cancelled);Err(error)}else{Ok(())}}

/// 具名十父受控宿主：十七实际片及state计B，十二owner真实分阶段计D，完整H/Q计E。
/// 非空输入彼此及state不重叠是前件；生产只读alias能力不受此宿主限制。
/// 先token/取消，再全长B和规划，然后ledger，worker返回后一律统一finish/seal。
/// O(n+m+LV+LE)时间/O(1)控制；不把测试框架、断言、外部Vec或机器栈计作此E。
pub fn owned_graph_round_trip(n:u64,r:u64,sources:&[u64],targets:&[u64],pv:&[u64],pe:&[u64],
    vf:&[u64],vp:&[u8],vv:&[u64],ef:&[u64],ep:&[u8],ev:&[u64],vo:&[u64],vt:&[u64],eo:&[u64],et:&[u64],er:&[u64],rp:&[u8],rv:&[u64],
    reserve_shortfall:u64,state:&CancellationState)->Result<Outcome>{
    let token=state.token();let observed=observe(token);observed?;
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);let budget_error=Error::new(ErrorCode::BudgetExceeded);
    let mut numeric=borrowed_bytes(sources,targets,pv,pe,vf,vp,vv,ef,ep,ev,vo,vt,eo,et,er,rp,rv);let borrowed=numeric?;
    let mut length=sources.len();let mut checked=cosmos_foundation::checked::checked_usize_to_u64(length);numeric=checked.ok_or(size_error);let m=numeric?;
    length=vt.len();checked=cosmos_foundation::checked::checked_usize_to_u64(length);numeric=checked.ok_or(size_error);let lv=numeric?;
    length=et.len();checked=cosmos_foundation::checked::checked_usize_to_u64(length);numeric=checked.ok_or(size_error);let le=numeric?;
    let planned=workspace_plan(n,m,lv,le);let plan=planned?;let plan_ref=&plan;
    let bounded=dynamic_bound(plan_ref);let peak=bounded?;let(dynamic,work,publication)=peak;let _=(work,publication);
    numeric=host_control_cost();let exit=numeric?;checked=borrowed.checked_add(exit);numeric=checked.ok_or(size_error);let subtotal=numeric?;
    checked=subtotal.checked_add(dynamic);numeric=checked.ok_or(size_error);let limit=numeric?;
    checked=limit.checked_sub(reserve_shortfall);numeric=checked.ok_or(budget_error);let reserved=numeric?;
    let created=ResourceLedger::new(borrowed,exit,reserved,limit);let ledger=created?;let ledger_ref=&ledger;
    let prepared_result=prepare_inputs(n,r,sources,targets,pv,pe,vf,vp,vv,ef,ep,ev,vo,vt,eo,et,er,rp,rv,ledger_ref,token);
    let outcome_result=finish_outcome(prepared_result,ledger_ref,token);outcome_result
}

/// 建立本次全部真实声明，再交唯一生产组合；成功Prepared不借任何局部输入对象。
/// 任一前置/组合错误返回前所有局部借用和owner结束；账目由外层统一seal。
pub fn prepare_inputs<'l>(n:u64,r:u64,sources:&[u64],targets:&[u64],pv:&[u64],pe:&[u64],
    vf_words:&[u64],vp_words:&[u8],vv_words:&[u64],ef_words:&[u64],ep_words:&[u8],ev_words:&[u64],vo_words:&[u64],vt_words:&[u64],eo_words:&[u64],et_words:&[u64],er_words:&[u64],rp_words:&[u8],rv_words:&[u64],ledger:&'l ResourceLedger,token:CancellationToken<'_>)->Result<PreparedDirectedRenumberedGraph<'l>>{
    let operation=observe(token);operation?;let source_result=DirectedGraphSource::new(n,sources,targets,token);let source=source_result?;let source_ref=&source;
    let originals=Domain::<OriginalSourceKind>::new(r);let originals_ref=&originals;
    let vf_result=VertexU64PropertyView::from_source(source_ref,vf_words,token);let vf=vf_result?;let vf_ref=&vf;
    let vp_result=PartialVertexU64PropertyView::from_source(source_ref,vp_words,vv_words,token);let vp=vp_result?;let vp_ref=&vp;
    let ef_result=EdgeU64PropertyView::from_source(source_ref,ef_words,token);let ef=ef_result?;let ef_ref=&ef;
    let ep_result=PartialEdgeU64PropertyView::from_source(source_ref,ep_words,ev_words,token);let ep=ep_result?;let ep_ref=&ep;
    let vo_result=VertexOriginsView::from_source(source_ref,originals_ref,vo_words,vt_words,token);let vo=vo_result?;let vo_ref=&vo;
    let eo_result=EdgeOriginsView::from_source(source_ref,originals_ref,eo_words,et_words,token);let eo=eo_result?;let eo_ref=&eo;
    let ev_result=EdgeVertexReferenceView::from_source(source_ref,er_words,token);let ev=ev_result?;let ev_ref=&ev;
    let ve_result=PartialVertexEdgeReferenceView::from_source(source_ref,rp_words,rv_words,token);let ve=ve_result?;let ve_ref=&ve;
    let request_result=DirectedRenumberingRequest::from_views(source_ref,originals_ref,pv,pe,vf_ref,vp_ref,ef_ref,ep_ref,vo_ref,eo_ref,ev_ref,ve_ref,token);let request=request_result?;let request_ref=&request;
    let prepared_result=cosmos_graph_ops::prepare_directed_renumbered_graph_result(request_ref,ledger,token);prepared_result
}
