//! 第一256字成功后同状态取消，原步进返回与前缀复核分列。
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::Building;
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot};
use crate::{RationalRef,common::{observe,read_u32}};
use super::{super::super::pack::{packed_layout,append_part_step},stage_plan::stage_plan};
pub(super) type CE=(usize,usize,Result<()>);
type CW=(Result<bool>,Option<CE>,LedgerSnapshot,LedgerSnapshot);
pub(super) type CO=(Result<bool>,Option<CE>,LedgerSnapshot,LedgerSnapshot,LedgerSnapshot);
fn check_prefix(actual:&[u32],source:&[u32],expected:usize)->Result<()> {
    let actual_len=actual.len();let source_len=source.len();let bad_count=expected>256;let bad_actual=actual_len!=expected;let bad_source=source_len<expected;
    if bad_count||bad_actual||bad_source {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let mut index=0;loop {let more=index<expected;if !more {break;}
        let a=take!(read_u32(actual,index));let b=take!(read_u32(source,index));let different=a!=b;
        if different {return Err(Error::new(ErrorCode::InternalInvariantViolation));}let advance=index+1;index=advance;
    }Ok(())
}
fn copy_failed(error:Error,ledger:&ResourceLedger)->CW {
    let a=ledger.snapshot();let b=ledger.snapshot();let r=Err(error);let progress=None;let work=(r,progress,a,b);work
}
macro_rules! copy_take {
    ($call:expr,$ledger:expr)=>{{let r=$call;match r {Ok(m)=>m,Err(e)=>return copy_failed(e,$ledger)}}};
}
fn copy_cancel_run(source:&RationalRef<'_,'_>,ledger:&ResourceLedger,state:&CancellationState,token:CancellationToken<'_>)->CW {
    let planned=copy_take!(packed_layout(source),ledger);let (layout,numerator_used,_d)=planned;
    let integer=source.numerator();let n=integer.magnitude();let ns=n.limbs();let too_short=numerator_used<=256;
    if too_short {return copy_failed(Error::new(ErrorCode::InternalInvariantViolation),ledger);}
    let mut owner=copy_take!(BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout),ledger);
    let business;let progress;let a;
    {
        let owner_ref=&mut owner;let mut loan=owner_ref.loan();let mut next=0;
        let loan_ref=&mut loan;let next_ref=&mut next;let first=append_part_step(ns,loan_ref,next_ref,token);
        let first=match first {Ok(done)=>done,Err(e)=>{drop(loan);drop(owner);return copy_failed(e,ledger)}};
        if first {drop(loan);drop(owner);return copy_failed(Error::new(ErrorCode::InternalInvariantViolation),ledger);}
        let loan_ref=&loan;let actual=loan_ref.as_slice();let before=loan_ref.len();
        let verified=check_prefix(actual,ns,next);match verified {Ok(())=>(),Err(e)=>{drop(loan);drop(owner);return copy_failed(e,ledger)}}
        state.request_cancel();let loan_ref=&mut loan;let next_ref=&mut next;business=append_part_step(ns,loan_ref,next_ref,token);
        let loan_ref=&loan;let actual=loan_ref.as_slice();let after=loan_ref.len();let verified=check_prefix(actual,ns,next);
        let observed=(before,after,verified);progress=Some(observed);a=ledger.snapshot();drop(loan);
    }
    drop(owner);let b=ledger.snapshot();let work=(business,progress,a,b);work
}
fn finish_copy(work:CW,ledger:&ResourceLedger)->Result<CO> {
    let (business,progress,a,b)=work;take!(ledger.seal());let sealed=ledger.snapshot();let out=(business,progress,a,b,sealed);Ok(out)
}
pub(super) fn copy_cancel_host(source:&RationalRef<'_,'_>,state:&CancellationState)->Result<CO> {
    let token=state.token();take!(observe(token));let plan=take!(stage_plan(source,false,0));let (b,e,r,l)=plan;
    let ledger=take!(ResourceLedger::new(b,e,r,l));let ledger_ref=&ledger;let work=copy_cancel_run(source,ledger_ref,state,token);
    let out=take!(finish_copy(work,ledger_ref));Ok(out)
}
