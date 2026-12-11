use cosmos_foundation::{CancellationState, CancellationToken, Result};
use cosmos_index::U64KeySource;
use cosmos_runtime::{ResourceLedger,LedgerSnapshot};
use cosmos_graph_checker::{OwnedSourceTreeResult,PreparedOwnedSourceTree};
use super::{plan::publish_plan, super::{prepare_owned_source_tree_result, super::checked::observe}};
pub(super) type PublishOutcome<K>=(Result<OwnedSourceTreeResult<K>>,LedgerSnapshot);

/// 具名发布宿主：先取消，内部建立Source与完整B/D/E，再一次准备/发布。
/// B含整个keys及State；E为实际父和及完整子链；D按真实布局与释放次序。
/// Source在完整worker返回消费后结束；成功收口后只快照与包装，不读业务。
/// O(n)时间/O(1)控制；调用者输入只读，所有未发布owner在错误返回前回收。
pub(super) fn publish_host<K>(keys:&[u64],state:&CancellationState,shortfall:u64)->Result<PublishOutcome<K>>{
    let token=state.token();
    let observed=observe(token);
    observed?;
    let constructed=U64KeySource::<K>::new(keys);
    let source=constructed?;
    let source_ref=&source;
    let planned=publish_plan(keys,source_ref,shortfall);
    let plans=planned?;
    let (borrowed,control,reserved,limit)=plans;
    let created=ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger=created?;
    let ledger_ref=&ledger;
    let prepared=prepare_owned_source_tree_result(source_ref,ledger_ref,token);
    drop(source);
    let finished=finish_prepared(prepared,ledger_ref,token);
    finished
}

/// 保留worker/finish原错误，回收returned P后才seal；seal失败如实外层返回。
/// 成功路径已经ClosedWithResult，仅取不可失败快照与包装，O(1)，无新申请。
pub(super) fn finish_prepared<K>(prepared:Result<PreparedOwnedSourceTree<'_,K>>,
    ledger:&ResourceLedger,token:CancellationToken<'_>,
)->Result<PublishOutcome<K>>{
    let result;
    match prepared {
        Err(worker_error)=>result=Err(worker_error),
        Ok(prepared)=>{
            let finished=prepared.finish_for_return(token);
            match finished {
                Ok(value)=>result=Ok(value),
                Err(failure)=>{
                    let (finish_error,returned)=failure;
                    drop(returned);
                    result=Err(finish_error);
                }
            }
        }
    }
    let result_ref=&result;
    match result_ref {
        Err(_)=>{let sealed=ledger.seal();sealed?;}
        Ok(_)=>{}
    }
    let snapshot=ledger.snapshot();
    let assembled=(result,snapshot);
    Ok(assembled)
}
