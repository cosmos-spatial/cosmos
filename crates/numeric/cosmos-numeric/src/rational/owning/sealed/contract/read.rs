//! 新调用中的原句柄/clone真实读取与取消判别；TG-N1即时核首个完整返回。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_runtime::{ResourceLedger,LedgerSnapshot};
use crate::{IntegerRef,NaturalRef,IntegerSign,integer_from_parts,natural_from_canonical_limbs,compare_integer,compare_natural,common::observe};
use super::{super::Rational,read_plan::{read_borrowed_bytes,read_plan},read_finish::finish_scalar};
pub(super) type RO=(Result<()>,LedgerSnapshot);
pub(super) fn verify_one(value:&Rational,n:&IntegerRef<'_>,d:&NaturalRef<'_>,token:CancellationToken<'_>)->Result<()> {
    let view=take!(value.as_ref(token));let view_ref=&view;let actual_n=view_ref.numerator();let actual_d=view_ref.denominator();
    let n_order=take!(compare_integer(actual_n,n,token));match n_order {Ordering::Equal=>(),Ordering::Less|Ordering::Greater=>return Err(Error::new(ErrorCode::InternalInvariantViolation))}
    let d_order=take!(compare_natural(actual_d,d,token));match d_order {Ordering::Equal=>(),Ordering::Less|Ordering::Greater=>return Err(Error::new(ErrorCode::InternalInvariantViolation))}Ok(())
}
pub(super) fn read_shared(value:&Rational,n:&IntegerRef<'_>,d:&NaturalRef<'_>,token:CancellationToken<'_>)->Result<()> {
    let clone=take!(value.try_clone());let clone_ref=&clone;take!(verify_one(value,n,d,token));take!(verify_one(clone_ref,n,d,token));drop(clone);Ok(())
}
pub(super) fn read_clone_cancel(value:&Rational,n:&IntegerRef<'_>,d:&NaturalRef<'_>,token:CancellationToken<'_>,state:&CancellationState)->Result<()> {
    let clone=take!(value.try_clone());let clone_ref=&clone;state.request_cancel();
    // 首个完整verify_one意外Ok必须立即转IIV，不能依赖外层末取消补报。
    let result=verify_one(clone_ref,n,d,token);let matched=match result {Err(error)=>{drop(clone);return Err(error)},Ok(matched)=>matched};let ()=matched;
    let error=Error::new(ErrorCode::InternalInvariantViolation);drop(clone);Err(error)
}
macro_rules! borrowed_read_host {
    ($name:ident,$value:ident,$state:ident,$token:ident,$n_ref:ident,$d_ref:ident,$run:expr,$late:stmt) => {
        pub(super) fn $name($value:&Rational,n:&[u32],sign:IntegerSign,d:&[u32],$state:&CancellationState,shortfall:u64)->Result<RO> {
            let $token=$state.token();take!(observe($token));let numerator=take!(natural_from_canonical_limbs(n,$token));let denominator=take!(natural_from_canonical_limbs(d,$token));
            let numerator=take!(integer_from_parts(sign,numerator,$token));let $n_ref=&numerator;let $d_ref=&denominator;
            let borrowed=take!(read_borrowed_bytes($value,n,d,true));let planned=take!(read_plan(borrowed,shortfall));let (b,e,r,l)=planned;
            let ledger=take!(ResourceLedger::new(b,e,r,l));let ledger_ref=&ledger;let business=$run;
            $late
            let out=take!(finish_scalar(business,ledger_ref,$token));Ok(out)
        }
    };
}
// 参数名作为宏参数传入，业务表达式与展开后的借用使用同一语法身份。
borrowed_read_host!(read_host,value,state,token,n_ref,d_ref,read_shared(value,n_ref,d_ref,token),{});
borrowed_read_host!(read_clone_cancel_host,value,state,token,n_ref,d_ref,read_clone_cancel(value,n_ref,d_ref,token,state),{});
borrowed_read_host!(read_after_run_cancel_host,value,state,token,n_ref,d_ref,read_shared(value,n_ref,d_ref,token),{state.request_cancel();});
