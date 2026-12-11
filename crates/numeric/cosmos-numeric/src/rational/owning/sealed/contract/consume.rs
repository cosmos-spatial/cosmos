//! 消费唯一原句柄，clone保活后真实释放原句柄，再读取并末释放clone。
use cosmos_foundation::{CancellationState,CancellationToken,Result};
use cosmos_runtime::ResourceLedger;
use crate::{IntegerRef,NaturalRef,IntegerSign,natural_from_canonical_limbs,integer_from_parts,common::observe};
use super::{super::Rational,read::{RO,verify_one},read_plan::{read_borrowed_bytes,read_plan},read_finish::finish_scalar};
fn read_consumed(value:Rational,n:&IntegerRef<'_>,d:&NaturalRef<'_>,token:CancellationToken<'_>)->Result<()> {
    let value_ref=&value;let clone=take!(value_ref.try_clone());drop(value);let clone_ref=&clone;
    take!(verify_one(clone_ref,n,d,token));drop(clone);Ok(())
}
pub(super) fn consume_read_host(value:Rational,n:&[u32],sign:IntegerSign,d:&[u32],state:&CancellationState,shortfall:u64)->Result<RO> {
    let token=state.token();take!(observe(token));let numerator=take!(natural_from_canonical_limbs(n,token));let denominator=take!(natural_from_canonical_limbs(d,token));
    let numerator=take!(integer_from_parts(sign,numerator,token));let n_ref=&numerator;let d_ref=&denominator;
    let value_ref=&value;let borrowed=take!(read_borrowed_bytes(value_ref,n,d,false));let planned=take!(read_plan(borrowed,shortfall));let (b,e,r,l)=planned;
    let ledger=take!(ResourceLedger::new(b,e,r,l));let ledger_ref=&ledger;let business=read_consumed(value,n_ref,d_ref,token);
    let out=take!(finish_scalar(business,ledger_ref,token));Ok(out)
}
