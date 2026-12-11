//! 存储真实归还后的seal、真实快照和成功末取消；业务错误保持。
use cosmos_foundation::{CancellationToken,Result};
use cosmos_runtime::{ResourceLedger,LedgerSnapshot};
use crate::{SquareClassification,common::observe};
/// 运行父已释放owner/loan；seal后snapshot，原业务Err不被末取消覆盖。
/// O(1)，无申请或共享可写状态；返回标量和真实snapshot，不交付工作存储。
pub(super) fn finish_square(ledger:&ResourceLedger,business:Result<SquareClassification>,cancel:CancellationToken<'_>)
    ->(Result<SquareClassification>,LedgerSnapshot) {
    let sealed=ledger.seal();let snapshot=ledger.snapshot();
    match sealed {
        Err(error)=>(Err(error),snapshot),
        Ok(())=>match business {
            Err(error)=>(Err(error),snapshot),
            Ok(classified)=>{
                let observed=observe(cancel);
                let final_result=match observed {Ok(())=>Ok(classified),Err(error)=>Err(error)};
                (final_result,snapshot)
            }
        }
    }
}
