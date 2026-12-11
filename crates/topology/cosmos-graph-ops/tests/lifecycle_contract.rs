use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode};
use cosmos_graph_schema::{DirectedGraphSource, DirectedTopologyCsrLayout};
use cosmos_graph_producer::build_directed_topology_csr;
use cosmos_graph_checker::{CheckedDirectedTopology, PreparedDirectedTopology, check_directed_topology_csr};
use cosmos_memory::SharedControlLayout;
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, LedgerState};
use cosmos_graph_ops::{prepare_directed_topology_result, directed_topology_operation_control_cost};
const EMPTY: CancellationToken<'static> = CancellationToken::empty();

// 这些为边界驱动，不宣称新增完整宿主准入；真实完整宿主另在 support/host。
fn ledger(layout: DirectedTopologyCsrLayout, shortfall: u64, extra: u64) -> ResourceLedger {
    let e = directed_topology_operation_control_cost().unwrap();
    let d = layout.allocation_layout().allocation_bytes();
    let q = SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes();
    let limit = e+d+q+extra;
    ResourceLedger::new(0,e,limit-shortfall,limit).unwrap()
}
fn checked<'s,'i,'l>(source: &'s DirectedGraphSource<'i>, layout: DirectedTopologyCsrLayout, ledger: &'l ResourceLedger)
    -> CheckedDirectedTopology<'s,'i,'l>
{
    let mut owner = BudgetedBuffer::try_allocate(ledger,layout.allocation_layout()).unwrap();
    build_directed_topology_csr(source,&mut owner.loan(),EMPTY).unwrap();
    let frozen = match owner.freeze(layout.element_count()) { Ok(value)=>value,Err(_)=>panic!("应封存") };
    match check_directed_topology_csr(source,frozen,EMPTY) { Ok(value)=>value,Err(_)=>panic!("应独立检查") }
}
fn prepared<'l>(source: &DirectedGraphSource<'_>, layout: DirectedTopologyCsrLayout, ledger: &'l ResourceLedger) -> PreparedDirectedTopology<'l> {
    prepare_directed_topology_result(source,layout,ledger,EMPTY).unwrap_or_else(|error|panic!("应准备：{error:?}"))
}

#[test]
fn foreign_source_rejected_before_control_and_original_checked_remains_readable() {
    let s = [0]; let t = [0];
    let source = DirectedGraphSource::new(1,&s,&t,EMPTY).unwrap();
    let foreign = DirectedGraphSource::new(1,&s,&t,EMPTY).unwrap();
    let layout = DirectedTopologyCsrLayout::new(1,1).unwrap();
    let ledger = ledger(layout,0,0);
    let owner = checked(&source,layout,&ledger);
    let before = ledger.snapshot();
    let address = owner.packed_for(&source).unwrap().as_ptr();
    let owner = match owner.try_prepare_for(&foreign) {
        Err((error,owner)) => { assert_eq!(error,Error::new(ErrorCode::ContractMismatch)); owner },
        Ok(_) => panic!("错源不可申请或发布"),
    };
    assert_eq!(ledger.snapshot(),before);
    assert_eq!(owner.packed_for(&source).unwrap(),&[1,1,0,0,0,1,0]);
    assert_eq!(owner.packed_for(&source).unwrap().as_ptr(),address);
    assert_eq!(owner.packed_for(&foreign).unwrap_err().code,ErrorCode::ContractMismatch);
    let owner = match owner.try_prepare_for(&source) { Ok(value)=>value,Err(_)=>panic!("原源应准备") };
    let result = match owner.finish_for_return(EMPTY) { Ok(value)=>value,Err(_)=>panic!("应收口") };
    assert_eq!(result.packed(),&[1,1,0,0,0,1,0]);
}

#[test]
fn control_budget_failure_restores_same_frozen_binding_and_responsibility() {
    let s = [0]; let t = [0];
    let source = DirectedGraphSource::new(1,&s,&t,EMPTY).unwrap();
    let layout = DirectedTopologyCsrLayout::new(1,1).unwrap();
    let ledger = ledger(layout,1,0);
    let owner = checked(&source,layout,&ledger);
    let before = ledger.snapshot();
    let address = owner.packed_for(&source).unwrap().as_ptr();
    let owner = match owner.try_prepare_for(&source) {
        Err((error,owner)) => { assert_eq!(error,Error::new(ErrorCode::BudgetExceeded)); owner },
        Ok(_) => panic!("控制预算缺1必须失败"),
    };
    assert_eq!(ledger.snapshot(),before);
    assert_eq!(owner.packed_for(&source).unwrap(),&[1,1,0,0,0,1,0]);
    assert_eq!(owner.packed_for(&source).unwrap().as_ptr(),address);
    drop(owner);
    assert_eq!(ledger.snapshot().used,ledger.snapshot().exit);
    ledger.seal().unwrap();
}

#[test]
fn last_cancel_after_worker_and_source_end_returns_prepared_before_seal() {
    let layout = DirectedTopologyCsrLayout::new(1,1).unwrap();
    let ledger = ledger(layout,0,0);
    let state = CancellationState::new();
    let s = [0]; let t = [0];
    let source = DirectedGraphSource::new(1,&s,&t,EMPTY).unwrap();
    let owner = prepared(&source,layout,&ledger);
    drop(source);
    let before = ledger.snapshot();
    state.request_cancel();
    let owner = match owner.finish_for_return(state.token()) {
        Err((error,owner)) => { assert_eq!(error,Error::new(ErrorCode::Cancelled)); owner },
        Ok(_) => panic!("最后取消必须阻止发布"),
    };
    assert_eq!(ledger.snapshot(),before);
    assert_eq!(before.state,LedgerState::Open);
    assert_eq!(before.used,before.exit+56+40);
    assert_eq!(before.pending,0);
    drop(owner);
    assert_eq!(ledger.snapshot().used,before.exit);
    ledger.seal().unwrap();
    assert_eq!(ledger.snapshot().state,LedgerState::Sealed);
    println!("GREEN 最后取消：原P返回、清理前Open；drop后seal，峰值={}",before.high_water);
}

#[test]
fn pending_rejection_preserves_complete_prepared_then_same_owner_retries() {
    let layout = DirectedTopologyCsrLayout::new(1,1).unwrap();
    let ledger = ledger(layout,0,1);
    let s = [0]; let t = [0];
    let source = DirectedGraphSource::new(1,&s,&t,EMPTY).unwrap();
    let owner = prepared(&source,layout,&ledger);
    let pending = ledger.lock(1).unwrap();
    let before = ledger.snapshot();
    let owner = match owner.finish_for_return(EMPTY) {
        Err((error,owner)) => { assert_eq!(error,Error::new(ErrorCode::InternalInvariantViolation)); owner },
        Ok(_) => panic!("尚有合法Pending不能收口"),
    };
    assert_eq!(ledger.snapshot(),before);
    pending.cancel();
    let before_retry = ledger.snapshot();
    let result = match owner.finish_for_return(EMPTY) { Ok(value)=>value,Err(_)=>panic!("撤销后同P应成功") };
    let mut expected = before_retry; expected.state = LedgerState::ClosedWithResult;
    assert_eq!(ledger.snapshot(),expected);
    drop(source);
    drop(ledger);
    assert_eq!(result.packed(),&[1,1,0,0,0,1,0]);
}

#[test]
fn real_worker_prepared_outlives_inputs_and_source_result_outlives_ledger() {
    let layout = DirectedTopologyCsrLayout::new(4,5).unwrap();
    let result = {
        let ledger = ledger(layout,0,0);
        let owner = {
            let s = vec![2,0,2,2,0]; let t = vec![2,1,2,0,0];
            let source = DirectedGraphSource::new(4,&s,&t,EMPTY).unwrap();
            prepared(&source,layout,&ledger)
        };
        assert_eq!(ledger.snapshot().state,LedgerState::Open);
        match owner.finish_for_return(EMPTY) { Ok(value)=>value,Err(_)=>panic!("输入结束后P仍可发布") }
    };
    assert_eq!(result.packed(),&[4,5,2,0,2,2,0,2,1,2,0,0,0,2,2,5,5,1,4,0,2,3]);
}
