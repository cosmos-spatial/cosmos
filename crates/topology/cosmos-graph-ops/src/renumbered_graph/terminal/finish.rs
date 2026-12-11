//! 唯一finish的完整恢复消费；成功后没有可失败尾部或观察动作。
use cosmos_foundation::{CancellationToken,Result};
use cosmos_graph_checker::{PreparedDirectedRenumberedGraph,DirectedRenumberedGraphResult};
use cosmos_runtime::ResourceLedger;
use cosmos_diagnostics::{Module,Site,Position,Trigger,NumberFact};
use super::raw::RawGraphInputs;
use super::super::{observed::ObservedGraphFailure,observed_input::topology_input};
#[cfg(test)] use core::cell::Cell;
#[cfg(test)] use super::contract::trace::Trace;

/// 真实finish失败返回完整Prepared；先实际drop，才能进入seal/报告边界。
/// 成功直接移动结果，独立于输入/state/ledger；O(1)控制，无申请或共享写。
pub(super) fn finish_prepared(prepared:PreparedDirectedRenumberedGraph<'_>,raw:&RawGraphInputs<'_>,ledger:&ResourceLedger,token:CancellationToken<'_>,dynamic_peak:u64,#[cfg(test)] trace:Option<&Cell<Trace>>)->Result<DirectedRenumberedGraphResult>{
 let finished=prepared.finish_for_return(token);
 match finished{Ok(matched_result)=>Ok(matched_result),Err(recovery)=>{
  let(error,returned_prepared)=recovery;let module=Module::GraphChecker;let site=Site::Commit;let position=Position::Unavailable;let trigger=Trigger::Unavailable;let current_request=NumberFact::Unavailable;
  let n_argument=raw.n;let m_argument=cosmos_foundation::checked::checked_usize_to_u64(raw.sources.len());let p_v_len=raw.p_v.len();let p_e_len=raw.p_e.len();let input=topology_input(n_argument,m_argument,p_v_len,p_e_len);
  let context=ObservedGraphFailure{module,site,position,trigger,input,current_request};let observed=Some(context);
  drop(returned_prepared);super::terminate::terminate_after_cleanup(error,observed,ledger,dynamic_peak,#[cfg(test)] trace)
 }}
}
