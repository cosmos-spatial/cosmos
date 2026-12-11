use cosmos_foundation::{Error,ErrorCode};
use cosmos_diagnostics::{Site,Position,Trigger,NumberFact,MissingFact};
use cosmos_index::U64KeySource;
use cosmos_memory::SharedControlLayout;
use super::{types::{TreeEntryPlan,TreeResources,TreePlanningProgress,TreeShapeFacts},super::{plan::{OwnedPlan,plan},failure::{TreeResult,failure_at}}};
/// 只读取同次成功规划，失败不补算未取得形状；O(1)，无扫描/申请/共享写。
fn capture_shape(work:&OwnedPlan,shape:&mut TreeShapeFacts)->TreeResult<()>{
 let temporary_ref=&work.0;let count=temporary_ref.node_count();
 let nodes_result=super::super::super::checked::to_u64(count);let nodes=match nodes_result{Ok(matched)=>matched,Err(error)=>{let note_site=Site::ResourcePlanning;let note_position=Position::NotApplicable;let note_trigger=Trigger::Unavailable;let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::NotApplicable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);return Err(note);}};
 shape.node_count=Some(nodes);let empty=nodes==0;let parents=if empty{0}else{nodes-1};
 shape.parent_count=Some(parents);let scratch_ref=&work.2;let bitmap_bytes=scratch_ref.allocation_bytes();
 shape.bitmap_bytes=Some(bitmap_bytes);Ok(())
}
/// 只为本层实际加法失败记录操作数；O(1)，精确整数，无申请/共享状态。
pub(super) fn checked_plan_add(left:u64,right:u64)->TreeResult<u64>{
 let checked=cosmos_foundation::checked::checked_add(left,right);
 match checked{Some(value)=>Ok(value),None=>{let code=ErrorCode::RepresentationCapacityExceeded;let error=Error::new(code);
 let note_site=Site::ResourcePlanning;let note_position=Position::NotApplicable;let note_trigger=Trigger::CheckedAddOverflow{left,right};let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::NotApplicable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);Err(note)}}
}
/// 唯一布局、真实完整D及E先形成，再计算R=L；无动态申请或策略重试。
/// n为源数，O(1)控制/规划；Dfinal+max(Dtemp,Dmarks,Dcontrol)，临时/位图按生产链先释放。
pub(super) fn plan_entry<K>(source:&U64KeySource<'_,K>,borrowed:u64,progress:&mut TreePlanningProgress)->TreeResult<TreeEntryPlan>{
 let n=source.len();let work_result=plan(n);let work=match work_result{Ok(matched)=>matched,Err(error)=>{let note_site=Site::ResourcePlanning;let note_position=Position::NotApplicable;let note_trigger=Trigger::Unavailable;let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::NotApplicable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);return Err(note);}};
 let work_ref=&work;let shape_ref=&mut progress.input;let captured=capture_shape(work_ref,shape_ref);
 match captured{Ok(())=>{},Err(note)=>return Err(note)}
 let control_layout_result=SharedControlLayout::<u64>::for_type();let control_layout=match control_layout_result{Ok(matched)=>matched,Err(error)=>{let note_site=Site::ResourcePlanning;let note_position=Position::NotApplicable;let note_trigger=Trigger::Unavailable;let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::NotApplicable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);return Err(note);}};
 let temporary_ref=&work.0;let final_ref=&work.1;let scratch_ref=&work.2;let control_ref=&control_layout;
 let temporary_allocation=temporary_ref.allocation_layout();let final_allocation=final_ref.allocation_layout();
 let temporary_allocation_ref=&temporary_allocation;let final_allocation_ref=&final_allocation;
 let dt=temporary_allocation_ref.allocation_bytes();let df=final_allocation_ref.allocation_bytes();
 let dm=scratch_ref.allocation_bytes();let dc=control_ref.allocation_bytes();let mut other=dt;
 let marks_larger=dm>other;if marks_larger{other=dm;}let control_larger=dc>other;if control_larger{other=dc;}
 let dynamic_result=checked_plan_add(df,other);let dynamic=match dynamic_result{Ok(matched)=>matched,Err(note)=>return Err(note)};
 progress.resource.dynamic_peak=Some(dynamic);
 let control_result=creation_control_cost::<K>();let control=match control_result{Ok(matched)=>matched,Err(error)=>{let note_site=Site::ResourcePlanning;let note_position=Position::NotApplicable;let note_trigger=Trigger::Unavailable;let note_request=NumberFact::NotApplicable;let note_missing_index=MissingFact::NotApplicable;let note=failure_at(error,note_site,note_position,note_trigger,note_request,note_missing_index);return Err(note);}};
 progress.resource.control=Some(control);
 let subtotal_result=checked_plan_add(borrowed,control);let subtotal=match subtotal_result{Ok(matched)=>matched,Err(note)=>return Err(note)};
 let total_result=checked_plan_add(subtotal,dynamic);let total=match total_result{Ok(matched)=>matched,Err(note)=>return Err(note)};
 progress.resource.reserved=Some(total);progress.resource.limit=Some(total);
 let resources=TreeResources{borrowed,control,dynamic_peak:dynamic,reserved:total,limit:total};
 let assembled=TreeEntryPlan{work,resources};Ok(assembled)
}
#[cfg(not(test))]
use super::cost::creation_control_cost;
#[cfg(test)]
use super::cost::test::test_creation_control_cost as creation_control_cost;
