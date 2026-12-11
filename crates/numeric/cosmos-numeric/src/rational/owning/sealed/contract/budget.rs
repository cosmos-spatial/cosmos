//! 独立pack/control预算接缝，不能误记为完整worker内部注入。
use cosmos_foundation::{CancellationState,CancellationToken,Result};
use cosmos_runtime::ResourceLedger;
use crate::{RationalRef,common::observe};
use super::{stage_plan::stage_plan,stage_finish::{GT,SO,dispose_plain,dispose_recovered,finish_gate},super::super::pack::pack_and_check};
pub(super) fn pack_budget_run(source:&RationalRef<'_,'_>,ledger:&ResourceLedger,token:CancellationToken<'_>)->GT {
    let attempt=pack_and_check(source,ledger,token);let gate=dispose_plain(attempt,ledger);gate
}
pub(super) fn control_budget_run(source:&RationalRef<'_,'_>,ledger:&ResourceLedger,token:CancellationToken<'_>)->GT {
    let checked=take_gate!(pack_and_check(source,ledger,token),ledger);
    let attempt=checked.try_prepare(token);let gate=dispose_recovered(attempt,ledger);gate
}
macro_rules! stage_host {
    ($name:ident,$run:ident,$control:expr,$shortfall:expr) => {
        pub(super) fn $name(source:&RationalRef<'_,'_>,state:&CancellationState)->Result<SO> {
            let token=state.token();take!(observe(token));let plan=take!(stage_plan(source,$control,$shortfall));let (b,e,r,l)=plan;
            let ledger=take!(ResourceLedger::new(b,e,r,l));let ledger_ref=&ledger;let gate=$run(source,ledger_ref,token);
            let out=take!(finish_gate(gate,ledger_ref));Ok(out)
        }
    };
}
stage_host!(pack_budget_host,pack_budget_run,false,1);
stage_host!(control_budget_host,control_budget_run,true,1);
