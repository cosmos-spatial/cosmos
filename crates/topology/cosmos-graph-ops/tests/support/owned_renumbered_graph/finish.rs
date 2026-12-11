use cosmos_foundation::{CancellationToken,Result};
use cosmos_graph_checker::{PreparedDirectedRenumberedGraph,DirectedRenumberedGraphResult};
use cosmos_runtime::{ResourceLedger,LedgerSnapshot};
pub type Outcome=(Result<DirectedRenumberedGraphResult>,LedgerSnapshot);
/// worker已清理后统一seal；finish失败先完整释放恢复Prepared再seal。
/// seal错误按既有合同成为外层Err；成功finish后仅无失败快照/Outcome，不运行Reader。
pub fn finish_outcome(business:Result<PreparedDirectedRenumberedGraph<'_>>,ledger:&ResourceLedger,token:CancellationToken<'_>)->Result<Outcome>{
    let run_result=match business{
        Ok(prepared)=>{let finished=prepared.finish_for_return(token);match finished{
            Ok(matched_result)=>Ok(matched_result),
            Err(finish_failure)=>{let(finish_error,returned_prepared)=finish_failure;drop(returned_prepared);Err(finish_error)}
        }},
        Err(worker_error)=>Err(worker_error)
    };
    let run_ref=&run_result;let failed=run_ref.is_err();if failed{let seal_result=ledger.seal();seal_result?;}
    let snapshot=ledger.snapshot();let assembled=(run_result,snapshot);Ok(assembled)
}
