//! 独立最终检查/恢复宿主，另有完整阶段E；不套普通十父E，不注入生产分配器。
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::*;
use cosmos_graph_checker::check_directed_renumbered_graph;
use cosmos_index::Domain;
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot};
use super::{fixtures::Input,planning::workspace_plan,host::observe};
#[derive(Clone,Copy,PartialEq,Eq)]
pub enum Mode{Check,WrongRequest,FinishCancel,FinishPending}
pub type StageOutcome=(Result<()>,LedgerSnapshot);

/// 借用B由测试驱动传入，包含17实际列、packed及state；非空范围均不重叠。
/// 独立六owner阶段取max(S+f,f+c+1)，额外1为合法Pending。worker结束后统一seal。
/// O(n+m+LV+LE+T)，错误实际释放全部候选/scratch/control再退账，无生产注入器。
pub fn stage_host(n:u64,r:u64,sources:&[u64],targets:&[u64],pv:&[u64],pe:&[u64],vf_words:&[u64],vp_words:&[u8],vv_words:&[u64],ef_words:&[u64],ep_words:&[u8],ev_words:&[u64],vo_words:&[u64],vt_words:&[u64],eo_words:&[u64],et_words:&[u64],er_words:&[u64],rp_words:&[u8],rv_words:&[u64],packed:&[u64],mode:Mode,borrowed:u64,state:&CancellationState)->Result<StageOutcome>{
    let token=state.token();let operation=observe(token);operation?;let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut checked=cosmos_foundation::checked::checked_usize_to_u64(sources.len());let mut numeric=checked.ok_or(size_error);let m=numeric?;
    checked=cosmos_foundation::checked::checked_usize_to_u64(vt_words.len());numeric=checked.ok_or(size_error);let lv=numeric?;
    checked=cosmos_foundation::checked::checked_usize_to_u64(et_words.len());numeric=checked.ok_or(size_error);let le=numeric?;
    let planned=workspace_plan(n,m,lv,le);let plan=planned?;let plan_ref=&plan;
    checked=cosmos_foundation::checked::checked_usize_to_u64(packed.len());numeric=checked.ok_or(size_error);let count=numeric?;
    let requested=BufferLayout::<u64>::for_capacity(count);let layout=requested?;
    let mut scratch=0u64;let mut bytes;let mut subtotal;
    macro_rules! add{($a:expr,$b:expr)=>{{checked=($a).checked_add($b);numeric=checked.ok_or(size_error);numeric?}};}
    bytes=plan_ref.0.allocation_bytes();scratch=add!(scratch,bytes);bytes=plan_ref.1.allocation_bytes();scratch=add!(scratch,bytes);
    bytes=plan_ref.2.allocation_bytes();scratch=add!(scratch,bytes);bytes=plan_ref.3.allocation_bytes();scratch=add!(scratch,bytes);bytes=plan_ref.4.allocation_bytes();scratch=add!(scratch,bytes);
    let f=layout.allocation_bytes();let c=plan_ref.10.allocation_bytes();let work=add!(scratch,f);subtotal=add!(f,c);let publication=add!(subtotal,1);let dynamic=work.max(publication);
    numeric=super::stage_cost::control_cost();let exit=numeric?;subtotal=add!(borrowed,exit);let limit=add!(subtotal,dynamic);
    let created=ResourceLedger::new(borrowed,exit,limit,limit);let ledger=created?;let ledger_ref=&ledger;
    let business=worker(n,r,sources,targets,pv,pe,vf_words,vp_words,vv_words,ef_words,ep_words,ev_words,vo_words,vt_words,eo_words,et_words,er_words,rp_words,rv_words,packed,mode,plan_ref,layout,ledger_ref,state,token);
    let seal_result=ledger_ref.seal();seal_result?;let snapshot=ledger_ref.snapshot();let assembled=(business,snapshot);Ok(assembled)
}

/// 仅本测试宿主组成真实声明及独立最终Frozen；当前所有恢复值均完整消费。
fn worker(n:u64,r:u64,sources:&[u64],targets:&[u64],pv:&[u64],pe:&[u64],vf_words:&[u64],vp_words:&[u8],vv_words:&[u64],ef_words:&[u64],ep_words:&[u8],ev_words:&[u64],vo_words:&[u64],vt_words:&[u64],eo_words:&[u64],et_words:&[u64],er_words:&[u64],rp_words:&[u8],rv_words:&[u64],packed:&[u64],mode:Mode,plan:&super::planning::Plan,layout:BufferLayout<u64>,ledger:&ResourceLedger,state:&CancellationState,token:CancellationToken<'_>)->Result<()>{
    let mut operation=observe(token);operation?;
    let source_result=DirectedGraphSource::new(n,sources,targets,token);let source=source_result?;let source_ref=&source;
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
    let mut allocated64=BudgetedBuffer::try_allocate(ledger,plan.0);let mut qv=allocated64?;allocated64=BudgetedBuffer::try_allocate(ledger,plan.1);let mut qe=allocated64?;
    let mut allocated8=BudgetedBuffer::try_allocate(ledger,plan.2);let mut bitmap=allocated8?;allocated8=BudgetedBuffer::try_allocate(ledger,plan.3);let mut vl=allocated8?;allocated8=BudgetedBuffer::try_allocate(ledger,plan.4);let mut el=allocated8?;
    allocated64=BudgetedBuffer::try_allocate(ledger,layout);let mut owner=allocated64?;
    {let mut loan=owner.loan();let length=packed.len();let mut at=0;let mut read;let mut value;
        while at<length{operation=observe(token);operation?;read=packed.get(at).copied().ok_or(Error::new(ErrorCode::InternalInvariantViolation));value=read?;operation=loan.append(value);operation?;at+=1;}}
    let frozen_result=owner.freeze(packed.len());let frozen=match frozen_result{Ok(matched)=>matched,Err(failure)=>{let(error,returned)=failure;drop(returned);return Err(error);}};
    let checked_result=check_directed_renumbered_graph(request_ref,frozen,&mut qv,&mut qe,&mut bitmap,&mut vl,&mut el,token);
    let checked_owner=match checked_result{Ok(matched)=>matched,Err(failure)=>{let(error,returned)=failure;drop(returned);return Err(error);}};
    drop(qv);drop(qe);drop(bitmap);drop(vl);drop(el);
    if mode==Mode::Check{drop(checked_owner);return Ok(());}
    if mode==Mode::WrongRequest{
        let other_result=DirectedRenumberingRequest::from_views(source_ref,originals_ref,pv,pe,vf_ref,vp_ref,ef_ref,ep_ref,vo_ref,eo_ref,ev_ref,ve_ref,token);let other=other_result?;let other_ref=&other;
        let wrong=checked_owner.try_prepare_for(other_ref,token);
        return match wrong{Ok(prepared)=>{drop(prepared);Ok(())},Err(failure)=>{let(error,restored)=failure;let retried=restored.try_prepare_for(request_ref,token);match retried{Ok(prepared)=>drop(prepared),Err(failure)=>{let(retry_error,returned)=failure;drop(returned);return Err(retry_error);}}Err(error)}};
    }
    let prepared_result=checked_owner.try_prepare_for(request_ref,token);let prepared=match prepared_result{Ok(matched)=>matched,Err(failure)=>{let(error,returned)=failure;drop(returned);return Err(error);}};
    let mut pending=None;
    if mode==Mode::FinishPending{let locked=ledger.lock(1);let receipt=locked?;pending=Some(receipt);}
    if mode==Mode::FinishCancel{state.request_cancel();}
    let finished=prepared.finish_for_return(token);
    if let Some(receipt)=pending{receipt.cancel();}
    match finished{Ok(object)=>{drop(object);Ok(())},Err(failure)=>{let(error,returned)=failure;drop(returned);Err(error)}}
}

/// 仅测试驱动的参数转交，不属于stage_host的受控E；Vec本体不传入受控入口。
pub fn exercise(input:&Input,packed:&[u64],mode:Mode,borrowed:u64,state:&CancellationState)->Result<StageOutcome>{
    stage_host(input.n,input.r,&input.sources,&input.targets,&input.pv,&input.pe,&input.vf,&input.vp,&input.vv,&input.ef,&input.ep,&input.ev,&input.vo,&input.vt,&input.eo,&input.et,&input.er,&input.rp,&input.rv,packed,mode,borrowed,state)
}
