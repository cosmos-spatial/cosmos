extern crate std;
use core::cell::Cell;
use core::mem::forget;
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferLayout, Frozen, SharedBuffer, SharedControlLayout};
use crate::{LedgerSnapshot, LedgerState, ResourceLedger, shared_result_control_cost};
use super::{BudgetedBuffer, PreparedResult};

fn ledger(extra: u64) -> ResourceLedger {
    let e = shared_result_control_cost::<u32>().unwrap();
    ResourceLedger::new(0,e,e+extra,e+extra).unwrap()
}
fn control_bytes() -> u64 { SharedControlLayout::<u32>::for_type().unwrap().allocation_bytes() }
fn frozen<'a>(ledger: &'a ResourceLedger, capacity: u64, values: &[u32]) -> BudgetedBuffer<'a,u32,Frozen> {
    let mut owner = BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(capacity).unwrap()).unwrap();
    for &value in values { owner.loan().append(value).unwrap(); }
    match owner.freeze(values.len()) { Ok(owner) => owner, Err(_) => panic!("应封存") }
}
fn prepare<'a>(owner: BudgetedBuffer<'a,u32,Frozen>) -> PreparedResult<'a,u32> {
    match owner.try_prepare_shared() { Ok(prepared) => prepared, Err((error,_)) => panic!("prepare错误{:?}",error.code) }
}
fn finish(owner: PreparedResult<'_,u32>) -> SharedBuffer<u32> {
    match owner.finish_for_return() { Ok(shared) => shared, Err((error,_)) => panic!("finish错误{:?}",error.code) }
}
fn responsibilities(prepared: &PreparedResult<'_,u32>) -> (Option<u64>,Option<u64>) {
    (prepared.release.payload.as_ref().map(|live|live.bytes()),prepared.release.control.as_ref().map(|live|live.bytes()))
}

#[test]
fn two_results_require_the_same_ledger_and_release_together() {
    let (buffers, address) = {
        let a = ledger(4 + 2 * control_bytes() + 1);
        let b = ledger(control_bytes());
        let first = prepare(frozen(&a, 1, &[17]));
        let foreign = prepare(frozen(&b, 0, &[]));
        let before = [a.snapshot(), b.snapshot()];
        let [first, foreign] = match PreparedResult::finish_two_for_return([first, foreign]) {
            Err((error, owners)) => {
                assert_eq!(error.code, ErrorCode::InternalInvariantViolation);
                owners
            }
            Ok(_) => panic!("异源账目不得一起移交"),
        };
        assert_eq!([a.snapshot(), b.snapshot()], before);
        drop(foreign);
        b.seal().unwrap();

        let second = prepare(frozen(&a, 0, &[]));
        let address = first.as_slice().as_ptr();
        let pending = a.lock(1).unwrap();
        let before = a.snapshot();
        let owners = match PreparedResult::finish_two_for_return([first, second]) {
            Err((error, owners)) => {
                assert_eq!(error.code, ErrorCode::InternalInvariantViolation);
                owners
            }
            Ok(_) => panic!("有待完成分配时不得移交"),
        };
        assert_eq!(a.snapshot(), before);
        pending.cancel();
        let mut expected = a.snapshot();
        expected.state = LedgerState::ClosedWithResult;
        let shared = match PreparedResult::finish_two_for_return(owners) {
            Ok(shared) => shared,
            Err(_) => panic!("暂存归还后应联合移交"),
        };
        assert_eq!(a.snapshot(), expected);
        (shared, address)
    };
    let [first, second] = buffers;
    assert!(second.as_slice().is_empty());
    drop(second);
    assert_eq!(first.as_slice().as_ptr(), address);
    assert_eq!(first.as_slice(), [17]);
}

#[test]
fn four_results_reject_a_foreign_directory_then_preserve_order_and_owners() {
    let control = crate::four_shared_results_control_cost::<u32>().unwrap();
    let extra = control + 16 + 4 * control_bytes();
    let a = ledger(extra);
    let b = ledger(extra);
    let prepared = [
        prepare(frozen(&a, 1, &[11])), prepare(frozen(&a, 1, &[22])),
        prepare(frozen(&a, 1, &[33])), prepare(frozen(&b, 1, &[44])),
    ];
    let before = [a.snapshot(), b.snapshot()];
    let receipts = prepared.each_ref().map(responsibilities);
    let mut intact = match PreparedResult::finish_four_for_return(prepared) {
        Err((e,owners)) => {
            assert_eq!(e.code, ErrorCode::InternalInvariantViolation);
            owners
        }
        Ok(_) => panic!("第四份目录的账目不同"),
    };
    assert_eq!(before,[a.snapshot(), b.snapshot()]);
    assert_eq!(receipts,intact.each_ref().map(responsibilities));
    intact[3] = prepare(frozen(&a,1,&[44]));
    b.seal().unwrap();
    let addresses = intact.each_ref().map(|item| item.as_slice().as_ptr());
    let mut want = a.snapshot();
    want.state = LedgerState::ClosedWithResult;
    let result = match PreparedResult::finish_four_for_return(intact) {
        Ok(owners) => owners,
        Err((e,_)) => panic!("四份同账移交失败 {:?}",e.code),
    };
    assert_eq!(a.snapshot(),want);
    assert_eq!(result.each_ref().map(|item| item.as_slice().as_ptr()),addresses);
    assert_eq!(result.each_ref().map(|item| item.as_slice()[0]),[11,22,33,44]);
}

#[test]
fn three_results_close_once_and_keep_exact_payload_owners() {
    let (shared, addresses) = {
        let ledger = ledger(8 + 3 * control_bytes());
        let prepared = [
            prepare(frozen(&ledger, 1, &[11])),
            prepare(frozen(&ledger, 0, &[])),
            prepare(frozen(&ledger, 1, &[22])),
        ];
        let addresses = prepared.each_ref().map(|owner| owner.as_slice().as_ptr());
        let mut expected = ledger.snapshot();
        expected.state = LedgerState::ClosedWithResult;
        let shared = match PreparedResult::finish_three_for_return(prepared) {
            Ok(shared) => shared,
            Err((error, _)) => panic!("三份载荷应一次移交，实际错误 {:?}", error.code),
        };
        assert_eq!(ledger.snapshot(), expected);
        (shared, addresses)
    };
    assert_eq!(shared.each_ref().map(|owner| owner.as_slice().as_ptr()), addresses);
    let [first, empty, last] = shared;
    drop(first);
    assert!(empty.as_slice().is_empty());
    assert_eq!(last.as_slice(), &[22]);
}

#[test]
fn three_results_reject_pending_and_unrelated_live_then_retry() {
    for live_extra in [false, true] {
        let ledger = ledger(12 + 3 * control_bytes() + 1);
        let prepared = [11, 22, 33].map(|value| prepare(frozen(&ledger, 1, &[value])));
        let pending = ledger.lock(1).unwrap();
        let (pending, live) = if live_extra {
            (None, Some(pending.complete()))
        } else {
            (Some(pending), None)
        };
        let before = ledger.snapshot();
        let receipts = prepared.each_ref().map(responsibilities);
        let addresses = prepared.each_ref().map(|owner| owner.as_slice().as_ptr());
        let prepared = match PreparedResult::finish_three_for_return(prepared) {
            Err((error, owners)) => {
                assert_eq!(error.code, ErrorCode::InternalInvariantViolation);
                owners
            }
            Ok(_) => panic!("存在其他责任时不得收口"),
        };
        assert_eq!(ledger.snapshot(), before);
        assert_eq!(prepared.each_ref().map(responsibilities), receipts);
        assert_eq!(prepared.each_ref().map(|owner| owner.as_slice().as_ptr()), addresses);
        if let Some(pending) = pending { pending.cancel(); }
        if let Some(live) = live { live.release(); }
        let shared = match PreparedResult::finish_three_for_return(prepared) {
            Ok(shared) => shared,
            Err(_) => panic!("清理其他责任后应能一次移交"),
        };
        assert_eq!(shared.each_ref().map(|owner| owner.as_slice()[0]), [11, 22, 33]);
        assert_eq!(ledger.snapshot().state, LedgerState::ClosedWithResult);
    }
}

#[test]
fn three_results_reject_foreign_third_owner_or_receipt() {
    let a = ledger(12 + 3 * control_bytes());
    let b = ledger(12 + 3 * control_bytes());
    let mut foreign = prepare(frozen(&b, 1, &[44]));
    let prepared = [
        prepare(frozen(&a, 1, &[11])),
        prepare(frozen(&a, 1, &[22])),
        foreign,
    ];
    let before = [a.snapshot(), b.snapshot()];
    let [first, second, mut third] = match PreparedResult::finish_three_for_return(prepared) {
        Err((error, owners)) => {
            assert_eq!(error.code, ErrorCode::InternalInvariantViolation);
            owners
        }
        Ok(_) => panic!("第三份所有者的账目不同"),
    };
    assert_eq!([a.snapshot(), b.snapshot()], before);
    foreign = prepare(frozen(&a, 1, &[33]));
    // 保持前三个 owner 自带的来源一致，仅将第三个控制责任换成同值异源责任。
    core::mem::swap(&mut third.release.control, &mut foreign.release.control);
    let before = [a.snapshot(), b.snapshot()];
    let prepared = [first, second, foreign];
    let receipts = prepared.each_ref().map(responsibilities);
    let [first, second, mut foreign] = match PreparedResult::finish_three_for_return(prepared) {
        Err((error, owners)) => {
            assert_eq!(error.code, ErrorCode::InternalInvariantViolation);
            assert_eq!(owners.each_ref().map(responsibilities), receipts);
            owners
        }
        Ok(_) => panic!("第三份控制责任与实际账目不一致"),
    };
    assert_eq!([a.snapshot(), b.snapshot()], before);
    core::mem::swap(&mut third.release.control, &mut foreign.release.control);
    drop([first, second, foreign, third]);
    a.seal().unwrap();
    b.seal().unwrap();
}
fn rejected(prepared: PreparedResult<'_,u32>) -> PreparedResult<'_,u32> {
    match prepared.finish_for_return() {
        Err((error,prepared)) => { assert_eq!(error.code,ErrorCode::InternalInvariantViolation); prepared }
        Ok(_) => panic!("不得收口"),
    }
}

#[test]
fn control_budget_and_null_failures_return_complete_original_owner() {
    let ledger = ledger(16+control_bytes()-1);
    let owner = frozen(&ledger,4,&[11,22]); let before = ledger.snapshot();
    let address = owner.as_slice().as_ptr(); let calls = Cell::new(0);
    let returned = match owner.prepare_with(|_| { calls.set(calls.get()+1); Err(Error::new(ErrorCode::AllocationFailed)) }) {
        Err((error,owner)) => { assert_eq!(error.code,ErrorCode::BudgetExceeded); owner }
        Ok(_) => panic!("预算必须拒绝"),
    };
    assert_eq!(calls.get(),0); assert_eq!(ledger.snapshot(),before);
    assert_eq!(returned.as_slice(),&[11,22]); assert_eq!(returned.as_slice().as_ptr(),address);
    assert_eq!(returned.capacity(),4); assert_eq!(returned.release.live.as_ref().unwrap().bytes(),16);
    drop(returned); ledger.seal().unwrap();

    let ledger = self::ledger(16+control_bytes());
    let owner = frozen(&ledger,4,&[11,22]); let before = ledger.snapshot();
    let address = owner.as_slice().as_ptr();
    let returned = match owner.prepare_with(|_| {
        assert_eq!(ledger.snapshot().pending,control_bytes());
        Err(Error::new(ErrorCode::AllocationFailed))
    }) {
        Err((error,owner)) => { assert_eq!(error.code,ErrorCode::AllocationFailed); owner }
        Ok(_) => panic!("模拟null必须失败"),
    };
    let mut expected = before; expected.high_water = before.used+control_bytes();
    assert_eq!(ledger.snapshot(),expected);
    assert_eq!(returned.as_slice(),&[11,22]); assert_eq!(returned.as_slice().as_ptr(),address);
    assert_eq!(returned.capacity(),4); assert_eq!(returned.allocation_bytes(),16);
    assert_eq!(returned.release.live.as_ref().unwrap().bytes(),16);
    drop(returned); ledger.seal().unwrap();
}

#[test]
fn pending_and_live_rejections_preserve_receipts_owner_snapshot_and_retry() {
    for live_extra in [false,true] {
        let ledger = ledger(16+control_bytes()+1);
        let prepared = prepare(frozen(&ledger,4,&[11,22]));
        let pending = ledger.lock(1).unwrap();
        let (pending,live) = if live_extra { (None,Some(pending.complete())) } else { (Some(pending),None) };
        let before = ledger.snapshot(); let receipts = responsibilities(&prepared);
        let address = prepared.as_slice().as_ptr();
        let prepared = rejected(prepared);
        assert_eq!(ledger.snapshot(),before); assert_eq!(responsibilities(&prepared),receipts);
        assert_eq!(prepared.as_slice(),&[11,22]); assert_eq!(prepared.as_slice().as_ptr(),address);
        assert_eq!(prepared.len(),2); assert_eq!(prepared.capacity(),4);
        assert_eq!(prepared.allocation_bytes(),16+control_bytes());
        if let Some(pending) = pending { pending.cancel(); }
        if let Some(live) = live { live.release(); }
        let before = ledger.snapshot();
        let shared = finish(prepared);
        let mut expected = before; expected.state = LedgerState::ClosedWithResult;
        assert_eq!(ledger.snapshot(),expected);
        assert_eq!(shared.as_slice(),&[11,22]);
        for bytes in [0,1,u64::MAX] {
            match ledger.lock(bytes) { Err(error) => assert_eq!(error.code,ErrorCode::InternalInvariantViolation), Ok(_) => panic!("封闭不可再申请") }
            assert_eq!(ledger.snapshot(),expected);
        }
        assert_eq!(ledger.seal().unwrap_err().code,ErrorCode::InternalInvariantViolation);
        let mut no_payload = None; let mut no_control = None;
        assert_eq!(ledger.close_with_result(&mut no_payload,&mut no_control).unwrap_err().code,ErrorCode::InternalInvariantViolation);
        assert_eq!(ledger.snapshot(),expected);
        drop(shared); assert_eq!(ledger.snapshot(),expected);
    }
}

#[test]
fn numeric_forget_blocks_close_without_leaking_actual_shared_storage() {
    for pending_only in [false,true] {
        let ledger = ledger(8+control_bytes()+1);
        let prepared = prepare(frozen(&ledger,2,&[11,22]));
        let pending = ledger.lock(1).unwrap();
        if pending_only { forget(pending); } else { forget(pending.complete()); }
        let before = ledger.snapshot(); let receipts = responsibilities(&prepared);
        let prepared = rejected(prepared);
        assert_eq!(ledger.snapshot(),before); assert_eq!(responsibilities(&prepared),receipts);
        drop(prepared);
        let after = ledger.snapshot();
        assert_eq!(after.used,after.exit+u64::from(!pending_only));
        assert_eq!(after.pending,u64::from(pending_only));
        assert_eq!(after.high_water,before.high_water);
        assert!(ledger.seal().is_err());
    }
}

#[test]
fn prepared_abandon_cancel_and_downstream_unwind_restore_e() {
    let ledger = ledger(16+control_bytes());
    let e = ledger.snapshot().exit;
    let prepared = prepare(frozen(&ledger,4,&[11,22]));
    drop(prepared); assert_eq!(ledger.snapshot().used,e); assert_eq!(ledger.snapshot().pending,0);
    let state = CancellationState::new();
    let cancelled = || -> Result<()> {
        let prepared = prepare(frozen(&ledger,4,&[11,22]));
        state.request_cancel();
        if state.token().is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        drop(prepared); Ok(())
    };
    assert_eq!(cancelled().unwrap_err().code,ErrorCode::Cancelled);
    assert_eq!(ledger.snapshot().used,e); assert_eq!(ledger.snapshot().pending,0);
    let unwind = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _prepared = prepare(frozen(&ledger,4,&[11,22]));
        std::panic!("仅测试PreparedResult下游unwind");
    }));
    assert!(unwind.is_err()); assert_eq!(ledger.snapshot().used,e); assert_eq!(ledger.snapshot().pending,0);
    ledger.seal().unwrap();
}

#[test]
fn zero_payload_keeps_control_and_consumes_only_control_responsibility() {
    let ledger = ledger(control_bytes()); let e = ledger.snapshot().exit;
    let prepared = prepare(frozen(&ledger,0,&[]));
    assert!(prepared.is_empty()); assert_eq!(prepared.capacity(),0); assert_eq!(prepared.len(),0);
    assert_eq!(prepared.payload_allocation_bytes(),0); assert_eq!(prepared.control_allocation_bytes(),control_bytes());
    assert_eq!(prepared.allocation_bytes(),control_bytes()); assert_eq!(responsibilities(&prepared),(None,Some(control_bytes())));
    drop(prepared); assert_eq!(ledger.snapshot().used,e);
    let prepared = prepare(frozen(&ledger,0,&[]));
    let before = ledger.snapshot(); let shared = finish(prepared);
    assert_eq!(ledger.snapshot().used-e,control_bytes()); assert_eq!(ledger.snapshot().high_water,before.high_water);
    assert_eq!(ledger.snapshot().state,LedgerState::ClosedWithResult); assert!(shared.as_slice().is_empty());
    assert_eq!(shared.allocation_bytes(),control_bytes());
    drop(shared); assert_eq!(ledger.snapshot().used,before.used);
}

/// 最小受审返回消费者：调用前规划，03C整理后封存，先独立核值及最终取消，
/// finish成功后直接返回；返回值不借ledger或cancel。不是几何Checker。
fn returned_after_local_ledger() -> (SharedBuffer<u32>,LedgerSnapshot) {
    let e = shared_result_control_cost::<u32>().unwrap().max(crate::compact_control_cost::<u32>().unwrap());
    let layout = BufferLayout::<u32>::for_capacity(4).unwrap();
    let ledger = ResourceLedger::new(0,e,e+32+control_bytes(),e+32+control_bytes()).unwrap();
    let mut owner = BudgetedBuffer::try_allocate(&ledger,layout).unwrap();
    owner.loan().append(11).unwrap(); owner.loan().append(22).unwrap();
    let owner = match owner.try_compact(CancellationToken::empty()) { Ok(owner)=>owner,Err(_)=>panic!("应整理") };
    let owner = match owner.freeze(2) { Ok(owner)=>owner,Err(_)=>panic!("应封存") };
    let prepared = prepare(owner);
    assert_eq!(prepared.as_slice(),&[11,22]); assert_eq!(prepared.capacity(),2);
    assert!(!CancellationToken::empty().is_cancelled());
    // 其后只有资源收口、按值快照和返回，无可失败业务或取消裁决。
    (finish(prepared),ledger.snapshot())
}

#[test]
fn result_outlives_creation_ledger_and_supports_shared_cross_thread_reads() {
    fn send_sync<T: Send+Sync+'static>() {}
    send_sync::<SharedBuffer<u32>>();
    let (original,history) = returned_after_local_ledger();
    assert_eq!(history.state,LedgerState::ClosedWithResult);
    assert_eq!(history.used-history.exit,original.allocation_bytes());
    assert_eq!(original.as_slice(),&[11,22]); let clone = original.try_clone().unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| assert_eq!(original.as_slice(),&[11,22]));
        scope.spawn(|| assert_eq!(clone.as_slice(),&[11,22]));
    });
    drop(original);
    std::thread::spawn(move || { assert_eq!(clone.as_slice(),&[11,22]); drop(clone); }).join().unwrap();
}
