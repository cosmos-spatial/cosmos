//! 检查与准备入口取消必须恢复同一完整owner；不引入生产注入参数。
use cosmos_foundation::{CancellationState,CancellationToken,Result};
use cosmos_runtime::ResourceLedger;
use crate::{RationalRef,common::observe};
use super::{super::{CheckedPacked,check_packed},super::super::pack::pack_and_check,
    stage_plan::stage_plan,stage_finish::{GT,SO,dispose_recovered,finish_gate}};
fn control_cancel_run(source:&RationalRef<'_,'_>,ledger:&ResourceLedger,state:&CancellationState,token:CancellationToken<'_>)->GT {
    let checked=take_gate!(pack_and_check(source,ledger,token),ledger);state.request_cancel();
    let attempt=checked.try_prepare(token);let gate=dispose_recovered(attempt,ledger);gate
}
fn check_cancel_run(source:&RationalRef<'_,'_>,ledger:&ResourceLedger,state:&CancellationState,token:CancellationToken<'_>)->GT {
    let checked=take_gate!(pack_and_check(source,ledger,token),ledger);
    let CheckedPacked {owner,sign:_sign,numerator_used:_n,denominator_used:_d}=checked;
    state.request_cancel();let attempt=check_packed(source,owner,token);let gate=dispose_recovered(attempt,ledger);gate
}
macro_rules! cancel_host {
    ($name:ident,$run:ident) => {
        pub(super) fn $name(source:&RationalRef<'_,'_>,state:&CancellationState)->Result<SO> {
            let token=state.token();take!(observe(token));let plan=take!(stage_plan(source,true,0));let (b,e,r,l)=plan;
            let ledger=take!(ResourceLedger::new(b,e,r,l));let ledger_ref=&ledger;let gate=$run(source,ledger_ref,state,token);
            let out=take!(finish_gate(gate,ledger_ref));Ok(out)
        }
    };
}
cancel_host!(control_cancel_host,control_cancel_run);
cancel_host!(check_cancel_host,check_cancel_run);
