use cosmos_foundation::{CancellationState,Error,ErrorCode,Result};
use cosmos_index::U64KeySource;
use cosmos_runtime::ResourceLedger;
use super::kinds::StageKind;
use super::super::{super::{plan::OwnedPlan,prepare::prepare_planned,failure::TreeFailureNote},publish::finish_prepared};
/// 每次真正准备一次；Source结束后才末取消，真实finish负责恢复Prepared消费。
/// O(n)/O(1)控制；任何返回不带owner，异常成功也先drop，无重试或共享账目。
pub(super) fn stage_worker<K>(source:U64KeySource<'_,K>,work:OwnedPlan,ledger:&ResourceLedger,state:&CancellationState,kind:StageKind)->Result<TreeFailureNote>{
 let source_ref=&source;let token=state.token();let prepared=prepare_planned(source_ref,work,ledger,token);
 let budget=match kind{StageKind::Budget|StageKind::BudgetPending=>true,_=>false};
 match prepared{Err(note)=>{drop(source);let error=note.original.error;if budget{Ok(note)}else{Err(error)}},Ok(owner)=>{
  drop(source);
  if budget{drop(owner);let code=ErrorCode::InternalInvariantViolation;let error=Error::new(code);Err(error)}
  else{state.request_cancel();let finished=finish_prepared(owner,token);match finished{Err(note)=>Ok(note),Ok(result)=>{drop(result);let code=ErrorCode::InternalInvariantViolation;let error=Error::new(code);Err(error)}}}
 }}
}
