use cosmos_foundation::{CancellationState,Result};
use super::{types::StagePlan,arithmetic::{add,sub}};
use super::super::{types::TreeEntryPlan,input::prepare_input,plan::plan_entry,types::new_planning_progress};
/// 无owner阶段先完成实际输入/规划，再扩展具名宿主E；shortfall只属私有测试。
/// O(1)，全部算术受检，错误显式结束Source，未申请存储。
pub(super) fn stage_plan<'i,K>(keys:&'i[u64],state:&CancellationState,shortfall:u64)->Result<StagePlan<'i,K>>{
 let mut progress=new_planning_progress();let cancellation=Some(state);let progress_ref=&mut progress;
 let input_result=prepare_input::<K>(keys,cancellation,progress_ref);
 let input=match input_result{Ok(matched)=>matched,Err(note)=>{let error=note.original.error;return Err(error);}};
 let(source,borrowed)=input;let source_ref=&source;
 let planned=plan_entry(source_ref,borrowed,&mut progress);
 let entry=match planned{Ok(matched)=>matched,Err(note)=>{let error=note.original.error;drop(source);return Err(error);}};
 let TreeEntryPlan{work,mut resources}=entry;let old_e=resources.control;let old_r=resources.reserved;let old_l=resources.limit;
 let quoted=super::cost::stage_control_query::<K>();let control=match quoted{Ok(matched)=>matched,Err(error)=>{drop(source);return Err(error);}};
 let difference=sub(control,old_e);let delta=match difference{Ok(matched)=>matched,Err(error)=>{drop(source);return Err(error);}};
 let increased=add(old_r,delta);let reserved=match increased{Ok(matched)=>matched,Err(error)=>{drop(source);return Err(error);}};
 let decreased=sub(reserved,shortfall);let admitted=match decreased{Ok(matched)=>matched,Err(error)=>{drop(source);return Err(error);}};
 let increased_limit=add(old_l,delta);let limit=match increased_limit{Ok(matched)=>matched,Err(error)=>{drop(source);return Err(error);}};
 resources.control=control;resources.reserved=admitted;resources.limit=limit;
 let shape=progress.input;let assembled=(source,work,resources,shape);Ok(assembled)
}
