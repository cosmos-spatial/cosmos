//! 创建完整错误owner清理和唯一生产finish；成功后只取快照返回。
use cosmos_foundation::{CancellationToken,Result};
use cosmos_runtime::{ResourceLedger,LedgerSnapshot};
use super::super::{PreparedRational,Rational};
pub(super) type PO=(Result<Rational>,LedgerSnapshot);
pub(super) fn finish_prepared(prepared:Result<PreparedRational<'_>>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<PO> {
    let business=match prepared {
        Err(error)=>Err(error),
        Ok(prepared)=>{
            let attempt=prepared.finish_for_return(token);
            match attempt {Ok(value)=>Ok(value),Err(pair)=>{let (error,returned)=pair;drop(returned);Err(error)}}
        }
    };
    let business_ref=&business;
    match business_ref {Err(_)=>{take!(ledger.seal());},Ok(_)=>()}
    let snapshot=ledger.snapshot();let outcome=(business,snapshot);Ok(outcome)
}
