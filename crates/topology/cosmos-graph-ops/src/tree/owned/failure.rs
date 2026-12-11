use cosmos_foundation::{Error,ErrorCode,CancellationToken};
use cosmos_diagnostics::{ErrorFacts,MissingFact,Site,Position,Trigger,NumberFact};
/// 唯一失败值只保存直接观察事实，不含owner、借用、回调或签发能力。
pub(in crate::tree::owned) struct TreeFailureNote {
 pub(in crate::tree::owned) original:ErrorFacts,
 pub(in crate::tree::owned) site:Site,
 pub(in crate::tree::owned) position:Position,
 pub(in crate::tree::owned) trigger:Trigger,
 pub(in crate::tree::owned) current_request:NumberFact,
}
pub(in crate::tree::owned) type TreeResult<T>=core::result::Result<T,TreeFailureNote>;
/// 原Error不改写，缺失阶段保持未知；O(1)，无申请或并发状态。
pub(in crate::tree::owned) fn error_facts(error:Error,index_if_absent:MissingFact)->ErrorFacts{
 ErrorFacts{error,stage_if_absent:MissingFact::Unavailable,index_if_absent}
}
/// 形成无资源责任的失败值；调用方完成owner消费后才能外传；O(1)，无申请。
pub(in crate::tree::owned) fn failure_at(error:Error,site:Site,position:Position,trigger:Trigger,current_request:NumberFact,index_if_absent:MissingFact)->TreeFailureNote{
 let original=error_facts(error,index_if_absent);
 TreeFailureNote{original,site,position,trigger,current_request}
}
/// 观察原token且不改变其状态；取消不填节点或请求，O(1)，无申请/共享写。
pub(in crate::tree::owned) fn observe_at(token:CancellationToken<'_>,site:Site)->TreeResult<()>{
 let observed=super::super::checked::observe(token);
 match observed{Ok(())=>Ok(()),Err(error)=>{
  let note_site=site;let note_position=Position::NotApplicable;let note_trigger=Trigger::NotApplicable;
  let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::NotApplicable;
  let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);
  Err(note)
 }}
}
