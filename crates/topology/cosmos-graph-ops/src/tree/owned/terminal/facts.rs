use cosmos_diagnostics::*;
use cosmos_runtime::{LedgerSnapshot,LedgerState};
use super::{types::{TreeShapeFacts,TreePlanningProgress},super::failure::TreeFailureNote};
/// 只投影已取得整数；未知不填零/不适用。O(1)，无资源或共享状态。
fn number_fact(value:Option<u64>)->NumberFact{match value{Some(matched)=>NumberFact::Known(matched),None=>NumberFact::Unavailable}}
/// 固定四项输入语义，完整NF分别形成；O(1)，不扫描输入。
fn source_tree_input(input:TreeShapeFacts)->Input{
 let source_occurrences=number_fact(input.source_count);let nodes=number_fact(input.node_count);
 let parents_len=number_fact(input.parent_count);let bitmap_bytes=number_fact(input.bitmap_bytes);
 Input::SourceTree{source_occurrences,nodes,parents_len,bitmap_bytes}
}
/// 无ledger的部分真实规划；E0不冒充完整E，O(1)，无申请/反向业务依赖。
pub(super) fn before_ledger_facts(failure:TreeFailureNote,progress:TreePlanningProgress)->TerminalFailureFacts{
 let TreeFailureNote{original,site,position,trigger,current_request:_current_request}=failure;
 let TreePlanningProgress{input:shape,resource:resource_plan}=progress;
 let input=source_tree_input(shape);
 let borrowed=number_fact(resource_plan.borrowed);let control=number_fact(resource_plan.control);let dynamic_peak=number_fact(resource_plan.dynamic_peak);let reserved=number_fact(resource_plan.reserved);let limit=number_fact(resource_plan.limit);
 let resource=Resource::WorkingSetPlan{borrowed,control,dynamic_peak,reserved,limit};
 let operation=Operation::SourceTree;let module=Module::GraphOps;let publication=Publication::NotPublished;let cleanup=Cleanup::NoStorageAcquired;
 TerminalFailureFacts{original,operation,module,site,position,trigger,input,resource,publication,cleanup}
}
/// 同次真实清理快照与原错误，不预测seal；异常ClosedWithResult也原样保留。
/// O(1)，只持有限值，报告前所有owner已结束，无新增申请或并发状态。
pub(super) fn after_ledger_facts(failure:TreeFailureNote,shape:TreeShapeFacts,snapshot:LedgerSnapshot,planned_dynamic_peak:u64,cleanup:Cleanup)->TerminalFailureFacts{
 let TreeFailureNote{original,site,position,trigger,current_request}=failure;
 let input=source_tree_input(shape);let actual_state=snapshot.state;
 let state=match actual_state{LedgerState::Open=>LedgerStateFact::Open,LedgerState::Sealed=>LedgerStateFact::Sealed,LedgerState::ClosedWithResult=>LedgerStateFact::ClosedWithResult};
 let publication=match actual_state{LedgerState::ClosedWithResult=>Publication::Unavailable,_=>Publication::NotPublished};
 let moment=SnapshotMoment::AfterCleanup;let planned=NumberFact::Known(planned_dynamic_peak);
 let resource=Resource::ObservedWithPlan{state,moment,borrowed:snapshot.borrowed,control:snapshot.exit,used:snapshot.used,pending:snapshot.pending,reserved:snapshot.reserved,high_water:snapshot.high_water,limit:snapshot.limit,current_request,planned_dynamic_peak:planned};
 let operation=Operation::SourceTree;let module=Module::GraphOps;
 TerminalFailureFacts{original,operation,module,site,position,trigger,input,resource,publication,cleanup}
}
