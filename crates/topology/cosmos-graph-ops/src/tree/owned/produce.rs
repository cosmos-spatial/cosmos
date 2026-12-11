use cosmos_foundation::CancellationToken;
use cosmos_diagnostics::{Site,Position,Trigger,NumberFact,MissingFact};
use cosmos_graph_schema::{SourceTreeLayout,OwnedSourceTreeLayout};
use cosmos_index::U64KeySource;
use cosmos_memory::{Building,Frozen};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use super::{copy::copy_temporary,failure::{TreeResult,failure_at,observe_at},super::produce::produce};
/// 单一临时树到最终Frozen；copy返回且借用结束后先drop临时，再处理final。
/// 每个失败完整消费恢复owner，Note不承接资源；n为源数，O(n)/O(1)控制，
/// D最多临时+最终完整块。实际归还后退账，无重试/unsafe/回调/共享写。
pub(super) fn produce_owned<'l,K>(source:&U64KeySource<'_,K>,temporary_layout:SourceTreeLayout,final_layout:OwnedSourceTreeLayout,ledger:&'l ResourceLedger,token:CancellationToken<'_>)->TreeResult<BudgetedBuffer<'l,u64,Frozen>>{
 let temporary_result=produce(source,temporary_layout,ledger,token);
 let temporary=match temporary_result{Ok(matched)=>matched,Err(error)=>{
 let note_site=Site::Construction;let note_position=Position::Unavailable;let note_trigger=Trigger::Unavailable;let note_request=NumberFact::Unavailable;let note_missing_index=MissingFact::Unavailable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);return Err(note);}};
 let site=Site::Construction;let observed=observe_at(token,site);
 match observed{Ok(())=>{},Err(note)=>{drop(temporary);return Err(note);}}
 let final_ref=&final_layout;let allocation=final_ref.allocation_layout();let allocation_ref=&allocation;
 let requested=allocation_ref.allocation_bytes();let expected=final_ref.element_count();
 let allocated=BudgetedBuffer::<u64,Building>::try_allocate(ledger,allocation);
 let mut building=match allocated{Ok(matched)=>matched,Err(error)=>{drop(temporary);
 let note_site=Site::Construction;let note_position=Position::NotApplicable;let note_trigger=Trigger::AllocationRequest{bytes:NumberFact::Known(requested)};let note_request=NumberFact::Known(requested);let note_missing_index=MissingFact::NotApplicable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);return Err(note);}};
 let copied={let temporary_ref=&temporary;let building_ref=&mut building;copy_temporary(source,temporary_ref,building_ref,token)};
 drop(temporary);
 match copied{Ok(())=>{},Err(error)=>{drop(building);let code=error.code;
 let note_site=Site::Construction;let note_position=Position::Unavailable;let note_trigger=match code{cosmos_foundation::ErrorCode::Cancelled=>Trigger::NotApplicable,_=>Trigger::Unavailable};let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::Unavailable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);return Err(note);}}
 let frozen=building.freeze(expected);
 match frozen{Ok(matched)=>Ok(matched),Err(failure)=>{let(error,recovered)=failure;drop(recovered);
 let note_site=Site::Construction;let note_position=Position::NotApplicable;let note_trigger=Trigger::Unavailable;let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::NotApplicable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);Err(note)}}
}