use cosmos_foundation::CancellationToken;
use cosmos_diagnostics::{Site,Position,Trigger,NumberFact,MissingFact};
use cosmos_graph_checker::{CheckedOwnedSourceTree,check_owned_source_tree};
use cosmos_index::U64KeySource;
use cosmos_memory::{BufferLayout,Building,Frozen};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use super::failure::{TreeResult,failure_at,observe_at};
/// 同源联合Checker独占签发；marks由Checker归还，恢复Frozen由本层消费。
/// n为源数，O(n)/O(1)控制，新D仅完整位图；失败不外传owner，无申请型清理/共享写。
pub(super) fn check_owned_frozen<'s,'i,'l,K>(source:&'s U64KeySource<'i,K>,frozen:BudgetedBuffer<'l,u64,Frozen>,scratch_layout:BufferLayout<u8>,ledger:&'l ResourceLedger,token:CancellationToken<'_>)->TreeResult<CheckedOwnedSourceTree<'s,'i,'l,K>>{
 let site=Site::Validation;let observed=observe_at(token,site);
 match observed{Ok(())=>{},Err(note)=>{drop(frozen);return Err(note);}}
 let scratch_ref=&scratch_layout;let requested=scratch_ref.allocation_bytes();
 let allocated=BudgetedBuffer::<u8,Building>::try_allocate(ledger,scratch_layout);
 let scratch=match allocated{Ok(matched)=>matched,Err(error)=>{drop(frozen);
 let note_site=Site::Validation;let note_position=Position::NotApplicable;let note_trigger=Trigger::AllocationRequest{bytes:NumberFact::Known(requested)};let note_request=NumberFact::Known(requested);let note_missing_index=MissingFact::NotApplicable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);return Err(note);}};
 let checked_result=check_owned_source_tree(source,frozen,scratch,token);
 match checked_result{Ok(matched)=>Ok(matched),Err(failure)=>{let(error,returned)=failure;drop(returned);let code=error.code;
 let note_site=Site::Validation;let note_position=Position::Unavailable;let note_trigger=match code{cosmos_foundation::ErrorCode::CandidateRejected=>Trigger::CandidateCheck,cosmos_foundation::ErrorCode::Cancelled=>Trigger::NotApplicable,_=>Trigger::Unavailable};let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::Unavailable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);Err(note)}}
}