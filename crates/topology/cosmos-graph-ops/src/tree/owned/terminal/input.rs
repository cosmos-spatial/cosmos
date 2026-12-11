use cosmos_foundation::CancellationState;
use cosmos_diagnostics::{Site,Position,Trigger,NumberFact,MissingFact};
use cosmos_index::U64KeySource;
use crate::borrowed_bytes::{u64_slice_range,cancellation_range,union_two};
use super::{types::TreePlanningProgress,super::failure::{TreeResult,failure_at}};
/// 两个真实槽的地址字节并集，不假设跨类型不相交；失败不填部分B。
/// O(1)，不读键或State值，不申请、不改变输入、不延长借用。
fn borrowed_input_bytes(keys:&[u64],cancellation:Option<&CancellationState>)->TreeResult<u64>{
 let keys_slot_result=u64_slice_range(keys);let keys_slot=match keys_slot_result{Ok(matched)=>matched,Err(error)=>{let note_site=Site::ResourcePlanning;let note_position=Position::NotApplicable;let note_trigger=Trigger::Unavailable;let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::NotApplicable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);return Err(note);}};
 let state_slot_result=cancellation_range(cancellation);let state_slot=match state_slot_result{Ok(matched)=>matched,Err(error)=>{let note_site=Site::ResourcePlanning;let note_position=Position::NotApplicable;let note_trigger=Trigger::Unavailable;let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::NotApplicable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);return Err(note);}};
 let mut ranges=[keys_slot,state_slot];let ranges_ref=&mut ranges;
 let union_result=union_two(ranges_ref);
 match union_result{Ok(value)=>Ok(value),Err(error)=>{let note_site=Site::ResourcePlanning;let note_position=Position::NotApplicable;let note_trigger=Trigger::Unavailable;let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::NotApplicable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);Err(note)}}
}
/// 长度/B成功后才记录有限事实；Source错误不伪造身份。O(1)，无申请或共享写。
pub(super) fn prepare_input<'i,K>(keys:&'i[u64],cancellation:Option<&CancellationState>,progress:&mut TreePlanningProgress)->TreeResult<(U64KeySource<'i,K>,u64)>{
 let length=keys.len();let n_result=super::super::super::checked::to_u64(length);let n=match n_result{Ok(matched)=>matched,Err(error)=>{let note_site=Site::InputPreparation;let note_position=Position::NotApplicable;let note_trigger=Trigger::Unavailable;let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::NotApplicable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);return Err(note);}};
 progress.input.source_count=Some(n);
 let borrowed_result=borrowed_input_bytes(keys,cancellation);
 let borrowed=match borrowed_result{Ok(matched)=>matched,Err(note)=>return Err(note)};
 progress.resource.borrowed=Some(borrowed);
 let source_result=U64KeySource::<K>::new(keys);let source=match source_result{Ok(matched)=>matched,Err(error)=>{let note_site=Site::InputPreparation;let note_position=Position::NotApplicable;let note_trigger=Trigger::Unavailable;let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::NotApplicable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);return Err(note);}};
 Ok((source,borrowed))
}
