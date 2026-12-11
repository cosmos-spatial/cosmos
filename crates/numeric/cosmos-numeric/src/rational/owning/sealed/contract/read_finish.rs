//! 两个具名标量实例共用finish：先seal，已成立错误保持，仅成功观察末取消。
use cosmos_foundation::{CancellationToken,Result};
use cosmos_runtime::{ResourceLedger,LedgerSnapshot};
use crate::common::observe;
pub(super) fn finish_scalar<Y>(business:Result<Y>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<(Result<Y>,LedgerSnapshot)> {
    take!(ledger.seal());
    // 最后观察只形成业务结果；所有分支共用下面唯一快照和返回tuple。
    let business=match business {Err(error)=>Err(error),Ok(value)=>{let result=observe(token);match result {Ok(())=>Ok(value),Err(error)=>Err(error)}}};
    let snapshot=ledger.snapshot();let out=(business,snapshot);Ok(out)
}
