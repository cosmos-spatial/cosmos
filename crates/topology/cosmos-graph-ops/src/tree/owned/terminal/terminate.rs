use cosmos_foundation::Error;
use cosmos_diagnostics::{Cleanup,MissingFact};
use cosmos_runtime::ResourceLedger;
use super::{types::{TreeShapeFacts,TreePlanningProgress},facts::{before_ledger_facts,after_ledger_facts},super::failure::{TreeFailureNote,error_facts}};
#[cfg(test)]
use core::cell::Cell;
#[cfg(test)]
use super::observation::{Trace,observe_before,observe_after};
/// 账前终止：原错保持，只报告一次；没有存储或虚构快照。O(1)，无申请/重试。
pub(super) fn finish_before_ledger(failure:TreeFailureNote,progress:TreePlanningProgress,#[cfg(test)] trace:&Cell<Trace>)->Error{
 let returned_error=failure.original.error;let facts=before_ledger_facts(failure,progress);let facts_ref=&facts;
 #[cfg(test)] let _before_observed:()=observe_before(trace);
 let outcome=cosmos_diagnostics::report_terminal_failure(facts_ref);
 #[cfg(test)] let _after_observed:()=observe_after(trace,facts,outcome);
 #[cfg(not(test))] let _=outcome;
 returned_error
}
/// 前件：本层全部owner已实际消费；真实seal后快照和一次报告，seal错误优先。
/// E仍覆盖报告直至真正返回；正常取消由真实机制抑制。O(1)，无新申请/重试/并发账目共享。
pub(super) fn finish_after_ledger(failure:TreeFailureNote,input:TreeShapeFacts,planned_dynamic_peak:u64,ledger:&ResourceLedger,#[cfg(test)] trace:&Cell<Trace>)->Error{
 let original_error=failure.original.error;let sealed=ledger.seal();let seal_for_cleanup=sealed;
 let selected_error=match sealed{Ok(())=>original_error,Err(seal_error_for_return)=>seal_error_for_return};
 let snapshot=ledger.snapshot();
 let cleanup=match seal_for_cleanup{Ok(())=>Cleanup::Completed,Err(seal_error_for_cleanup)=>{
  let missing_index=MissingFact::NotApplicable;let cleanup_error=error_facts(seal_error_for_cleanup,missing_index);Cleanup::ErrorReturned(cleanup_error)
 }};
 let facts=after_ledger_facts(failure,input,snapshot,planned_dynamic_peak,cleanup);let facts_ref=&facts;
 #[cfg(test)] let _before_observed:()=observe_before(trace);
 let outcome=cosmos_diagnostics::report_terminal_failure(facts_ref);
 #[cfg(test)] let _after_observed:()=observe_after(trace,facts,outcome);
 #[cfg(not(test))] let _=outcome;
 selected_error
}
