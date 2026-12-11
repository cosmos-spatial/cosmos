use cosmos_foundation::{CancellationToken,Result};
use cosmos_diagnostics::{Site,Position,Trigger,NumberFact,MissingFact};
use cosmos_graph_checker::{CheckedOwnedSourceTree,PreparedOwnedSourceTree};
use cosmos_index::U64KeySource;
use cosmos_runtime::ResourceLedger;
use super::{plan::{plan,OwnedPlan},produce::produce_owned,check::check_owned_frozen,failure::{TreeResult,failure_at,observe_at}};
/// 原可组合入口保持裸Error且不报告；同一完整生产链，无提前发布。
/// n为源数，O(n)/O(1)控制；完整返回后Source可结束，K不增加trait/寿命界。
pub fn prepare_owned_source_tree_result<'l,K>(source:&U64KeySource<'_,K>,ledger:&'l ResourceLedger,token:CancellationToken<'_>)->Result<PreparedOwnedSourceTree<'l,K>>{
 let observed=super::super::checked::observe(token);match observed{Ok(())=>{},Err(error)=>return Err(error)}
 let n=source.len();let planned=plan(n);let work=match planned{Ok(matched_plan)=>matched_plan,Err(error)=>return Err(error)};
 let prepared=prepare_planned(source,work,ledger,token);
 match prepared{Ok(matched_prepared)=>Ok(matched_prepared),Err(note)=>{let returned_error=note.original.error;Err(returned_error)}}
}
/// 已规划唯一worker，布局不再重算；失败返回前全部owner已消费。O(n)/O(1)，无并发账目共享。
pub(in crate::tree::owned) fn prepare_planned<'l,K>(source:&U64KeySource<'_,K>,work:OwnedPlan,ledger:&'l ResourceLedger,token:CancellationToken<'_>)->TreeResult<PreparedOwnedSourceTree<'l,K>>{
 let(temporary,final_layout,scratch)=work;
 let produced=produce_owned(source,temporary,final_layout,ledger,token);
 let frozen=match produced{Ok(matched)=>matched,Err(note)=>return Err(note)};
 let checked_result=check_owned_frozen(source,frozen,scratch,ledger,token);
 let checked=match checked_result{Ok(matched)=>matched,Err(note)=>return Err(note)};
 prepare_checked(checked,source)
}
/// 最终入口建账后的明确取消边界；O(n)/O(1)，不改变原组合入口观察次序。
pub(in crate::tree::owned) fn prepare_for_entry<'l,K>(source:&U64KeySource<'_,K>,work:OwnedPlan,ledger:&'l ResourceLedger,token:CancellationToken<'_>)->TreeResult<PreparedOwnedSourceTree<'l,K>>{
 let site=Site::Construction;let observed=observe_at(token,site);match observed{Ok(())=>{},Err(note)=>return Err(note)}
 prepare_planned(source,work,ledger,token)
}
/// 同一实际Source准备共享；任何错误恢复Checked先释放，再返回无owner Note。
/// O(1)控制，真实控制块D按已规划链覆盖，无签发旁路或失败重试。
fn prepare_checked<'s,'i,'l,K>(checked:CheckedOwnedSourceTree<'s,'i,'l,K>,source:&U64KeySource<'i,K>)->TreeResult<PreparedOwnedSourceTree<'l,K>>{
 let prepared=checked.try_prepare_for(source);
 match prepared{Ok(matched)=>Ok(matched),Err(failure)=>{let(error,returned)=failure;drop(returned);
 let note_site=Site::Commit;let note_position=Position::NotApplicable;let note_trigger=Trigger::Unavailable;let note_request=NumberFact::Unavailable;let note_missing_index=MissingFact::NotApplicable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);Err(note)}}
}