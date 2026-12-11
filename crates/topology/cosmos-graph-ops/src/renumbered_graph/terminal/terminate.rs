//! 唯一失败报告边界；日志结果不覆盖业务/清理错误，E保持到真正返回。
use cosmos_foundation::{Error,Result};
use cosmos_graph_checker::DirectedRenumberedGraphResult;
use cosmos_runtime::ResourceLedger;
use cosmos_diagnostics::Cleanup;
use super::{planning_types::PlanningProgress,facts::{before_ledger_facts,after_ledger_facts,error_facts}};
use super::super::observed::FailureSlot;
#[cfg(test)]
use core::cell::Cell;
#[cfg(test)]
use super::contract::trace::{Trace,observe_before,observe_after};

/// 账前无存储、无seal/snapshot；真实部分计划形成一次报告后原错返回。
/// 正常取消由真实机制抑制，后端失败不重试；O(1)，无动态申请。
pub(super) fn terminate_before_ledger(error:Error,observed:FailureSlot,progress:PlanningProgress)->Result<DirectedRenumberedGraphResult>{
 let progress_ref=&progress;let facts=before_ledger_facts(error,observed,progress_ref);let facts_ref=&facts;let outcome=cosmos_diagnostics::report_terminal_failure(facts_ref);let _=outcome;Err(error)
}
/// 前件：所有业务owner及完整恢复值已经实际消费；随后seal→snapshot→一次report。
/// seal错优先，Facts保留原错及清理错；O(1)，不申请/重扫，不伪造Sealed。
pub(super) fn terminate_after_cleanup(business_error:Error,observed:FailureSlot,ledger:&ResourceLedger,dynamic_peak:u64,#[cfg(test)] trace:Option<&Cell<Trace>>)->Result<DirectedRenumberedGraphResult>{
 let sealed=ledger.seal();let seal_for_cleanup=sealed;let selected_error=match sealed{Ok(())=>business_error,Err(seal_error_for_return)=>seal_error_for_return};let snapshot=ledger.snapshot();
 let cleanup=match seal_for_cleanup{Ok(())=>Cleanup::Completed,Err(seal_error_for_cleanup)=>{let cleanup_error=error_facts(seal_error_for_cleanup);Cleanup::ErrorReturned(cleanup_error)}};
 let facts=after_ledger_facts(business_error,observed,snapshot,dynamic_peak,cleanup);let facts_ref=&facts;
 #[cfg(test)] if let Some(cell)=trace{observe_before(cell);}
 let outcome=cosmos_diagnostics::report_terminal_failure(facts_ref);
 #[cfg(test)] if let Some(cell)=trace{observe_after(cell,facts,outcome);}
 #[cfg(not(test))] let _=outcome;
 Err(selected_error)
}
