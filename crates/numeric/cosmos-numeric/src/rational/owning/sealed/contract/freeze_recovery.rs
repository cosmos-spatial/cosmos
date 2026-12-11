//! 构建后的错误expected_len必须完整恢复Building再释放，不能发布半值。
use cosmos_foundation::{CancellationState,CancellationToken,Result};
use cosmos_memory::Building;
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{RationalRef,common::observe};
use super::{super::super::pack::{packed_layout,append_part},stage_plan::stage_plan,
    stage_finish::{GT,SO,dispose_recovered,finish_gate}};
pub(super) fn make_packed_building<'l>(source:&RationalRef<'_,'_>,ledger:&'l ResourceLedger,token:CancellationToken<'_>)
    ->Result<(BudgetedBuffer<'l,u32,Building>,usize)> {
    take!(observe(token));let planned=take!(packed_layout(source));let (layout,_n,_d)=planned;let layout_ref=&layout;let total=layout_ref.capacity();
    let mut owner=take!(BudgetedBuffer::try_allocate(ledger,layout));let owner_ref=&mut owner;let mut loan=owner_ref.loan();
    let integer=source.numerator();let n=integer.magnitude();let d=source.denominator();let ns=n.limbs();let ds=d.limbs();
    let loan_ref=&mut loan;take!(append_part(ns,loan_ref,token));let loan_ref=&mut loan;take!(append_part(ds,loan_ref,token));
    drop(loan);let out=(owner,total);Ok(out)
}
fn freeze_recovery_run(source:&RationalRef<'_,'_>,ledger:&ResourceLedger,token:CancellationToken<'_>)->GT {
    let built=take_gate!(make_packed_building(source,ledger,token),ledger);let (owner,total)=built;
    // 规范分母至少一字，total≥1；不读取未初始化尾部，不改变实际容量。
    let wrong=total-1;let attempt=owner.freeze(wrong);let gate=dispose_recovered(attempt,ledger);gate
}
pub(super) fn freeze_recovery_host(source:&RationalRef<'_,'_>,state:&CancellationState)->Result<SO> {
    let token=state.token();take!(observe(token));let plan=take!(stage_plan(source,false,0));let (b,e,r,l)=plan;
    let ledger=take!(ResourceLedger::new(b,e,r,l));let ledger_ref=&ledger;let gate=freeze_recovery_run(source,ledger_ref,token);
    let out=take!(finish_gate(gate,ledger_ref));Ok(out)
}
