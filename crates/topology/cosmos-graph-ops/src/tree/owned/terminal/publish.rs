use cosmos_foundation::CancellationToken;
use cosmos_diagnostics::{Site,Position,Trigger,NumberFact,MissingFact};
use cosmos_graph_checker::{PreparedOwnedSourceTree,OwnedSourceTreeResult};
use super::super::failure::{TreeResult,failure_at};
/// 真实发布只尝试一次；失败完整恢复Prepared并释放，成功直接返回无失败尾。
/// O(1)控制，无新申请、换token、重试、报告或并发账目共享。
pub(super) fn finish_prepared<K>(prepared:PreparedOwnedSourceTree<'_,K>,token:CancellationToken<'_>)->TreeResult<OwnedSourceTreeResult<K>>{
 let finished=prepared.finish_for_return(token);
 match finished{Ok(matched)=>Ok(matched),Err(failure)=>{let(error,returned)=failure;drop(returned);let code=error.code;
  let note_site=Site::Commit;let note_position=Position::NotApplicable;
  let note_trigger=match code{cosmos_foundation::ErrorCode::Cancelled=>Trigger::NotApplicable,_=>Trigger::Unavailable};
  let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::NotApplicable;
  let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);Err(note)
 }}
}
