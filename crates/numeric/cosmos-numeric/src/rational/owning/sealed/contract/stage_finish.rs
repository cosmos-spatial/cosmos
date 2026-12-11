//! 实际owner清理前后快照；错误保持，seal失败不伪造完成。
use cosmos_foundation::{Error,Result};
use cosmos_runtime::{ResourceLedger,LedgerSnapshot};
pub(super) type GT=(Result<()>,LedgerSnapshot,LedgerSnapshot);
pub(super) type SO=(Result<()>,LedgerSnapshot,LedgerSnapshot,LedgerSnapshot);
pub(super) fn failed_gate(error:Error,ledger:&ResourceLedger)->GT {let a=ledger.snapshot();let b=ledger.snapshot();let r=Err(error);let gate=(r,a,b);gate}
pub(super) fn dispose_plain<Y>(attempt:Result<Y>,ledger:&ResourceLedger)->GT {
    let a=ledger.snapshot();let business=match attempt {Ok(owner)=>{drop(owner);Ok(())},Err(error)=>Err(error)};let b=ledger.snapshot();let gate=(business,a,b);gate
}
pub(super) fn dispose_recovered<Y,Z>(attempt:core::result::Result<Y,(Error,Z)>,ledger:&ResourceLedger)->GT {
    let a=ledger.snapshot();let business=match attempt {Ok(owner)=>{drop(owner);Ok(())},Err(pair)=>{let (error,owner)=pair;drop(owner);Err(error)}};let b=ledger.snapshot();let gate=(business,a,b);gate
}
pub(super) fn finish_gate(gate:GT,ledger:&ResourceLedger)->Result<SO> {
    let (business,a,b)=gate;take!(ledger.seal());let sealed=ledger.snapshot();let out=(business,a,b,sealed);Ok(out)
}
