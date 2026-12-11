//! 唯一账目合同宿主；边界手列，逐笔 u128 参考模型独立重算分类总和。

use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_runtime::{LedgerSnapshot, LedgerState, LiveCharge, PendingCharge, ResourceLedger};

#[path = "support/reference_model.rs"]
mod reference_model;

fn assert_failure<T>(actual: Result<T>, expected: ErrorCode) {
    match actual {
        Err(error) => assert_eq!(error, Error::new(expected)),
        Ok(_) => panic!("期望错误 {expected:?}，却得到成功"),
    }
}

#[test]
fn construction_and_error_priority() {
    let zero = ResourceLedger::new(0, 0, 0, 0).unwrap();
    assert_eq!(zero.snapshot(), LedgerSnapshot {
        state: LedgerState::Open, borrowed: 0, exit: 0, used: 0,
        pending: 0, reserved: 0, high_water: 0, limit: 0,
    });
    zero.seal().unwrap();
    assert_eq!(zero.snapshot().state, LedgerState::Sealed);

    let ledger = ResourceLedger::new(1, 2, 7, 10).unwrap();
    assert_eq!(ledger.snapshot(), LedgerSnapshot {
        state: LedgerState::Open, borrowed: 1, exit: 2, used: 2,
        pending: 0, reserved: 7, high_water: 3, limit: 10,
    });
    for (borrowed, exit, reserved, limit, code) in [
        (u64::MAX, 1, u64::MAX, u64::MAX, ErrorCode::RepresentationCapacityExceeded),
        (u64::MAX, 1, 0, 0, ErrorCode::RepresentationCapacityExceeded),
        (0, 0, 2, 1, ErrorCode::BudgetExceeded),
        (2, 3, 4, 10, ErrorCode::BudgetExceeded),
    ] {
        assert_failure(ResourceLedger::new(borrowed, exit, reserved, limit), code);
    }
}

#[test]
fn lock_failures_preserve_full_snapshot_and_exact_coverage_succeeds() {
    let ledger = ResourceLedger::new(1, 2, 7, 10).unwrap();
    for (bytes, code) in [(0, ErrorCode::InternalInvariantViolation), (5, ErrorCode::BudgetExceeded)] {
        let before = ledger.snapshot();
        assert_failure(ledger.lock(bytes), code);
        assert_eq!(ledger.snapshot(), before);
    }
    let pending = ledger.lock(4).unwrap();
    assert_eq!(pending.bytes(), 4);
    assert_eq!(ledger.snapshot().pending, 4);
    assert_eq!(ledger.snapshot().high_water, 7);
    let before = ledger.snapshot();
    assert_failure(ledger.lock(1), ErrorCode::BudgetExceeded);
    assert_eq!(ledger.snapshot(), before);
    assert_failure(ledger.seal(), ErrorCode::InternalInvariantViolation);
    assert_eq!(ledger.snapshot(), before);

    let live = pending.complete();
    assert_eq!(live.bytes(), 4);
    let complete = ledger.snapshot();
    assert_eq!(complete.pending, 0);
    assert_eq!(complete.used, 6);
    assert_eq!(complete.high_water, 7);
    assert_failure(ledger.lock(1), ErrorCode::BudgetExceeded);
    assert_failure(ledger.seal(), ErrorCode::InternalInvariantViolation);
    assert_eq!(ledger.snapshot(), complete);
    live.release();
    assert_eq!(ledger.snapshot().used, 2);
    assert_eq!(ledger.snapshot().high_water, 7);
    ledger.seal().unwrap();
    let sealed = ledger.snapshot();
    assert_eq!(sealed.borrowed, 1);
    assert_eq!(sealed.exit, 2);
    assert_eq!(sealed.state, LedgerState::Sealed);
    assert_failure(ledger.seal(), ErrorCode::InternalInvariantViolation);
    for bytes in [0, 1, u64::MAX] {
        assert_failure(ledger.lock(bytes), ErrorCode::InternalInvariantViolation);
        assert_eq!(ledger.snapshot(), sealed);
    }
}

#[test]
fn u64_extremes_remain_exact_without_wrapping_or_saturation() {
    let fixed = ResourceLedger::new(u64::MAX, 0, u64::MAX, u64::MAX).unwrap();
    let before = fixed.snapshot();
    assert_failure(fixed.lock(1), ErrorCode::BudgetExceeded);
    assert_eq!(fixed.snapshot(), before);
    fixed.seal().unwrap();

    let ledger = ResourceLedger::new(0, 0, u64::MAX, u64::MAX).unwrap();
    let pending = ledger.lock(u64::MAX).unwrap();
    assert_eq!(pending.bytes(), u64::MAX);
    assert_eq!(ledger.snapshot().pending, u64::MAX);
    let live = pending.complete();
    assert_eq!(live.bytes(), u64::MAX);
    assert_eq!(ledger.snapshot().used, u64::MAX);
    let full = ledger.snapshot();
    assert_failure(ledger.lock(1), ErrorCode::BudgetExceeded);
    assert_eq!(ledger.snapshot(), full);
    live.release();
    assert_eq!(ledger.snapshot().used, 0);
    assert_eq!(ledger.snapshot().high_water, u64::MAX);
    ledger.seal().unwrap();

    let mixed = ResourceLedger::new(u64::MAX - 2, 1, u64::MAX, u64::MAX).unwrap();
    let pending = mixed.lock(1).unwrap();
    assert_eq!(mixed.snapshot().high_water, u64::MAX);
    pending.cancel();
    assert_eq!(mixed.snapshot().pending, 0);
    assert_eq!(mixed.snapshot().used, 1);
    assert_eq!(mixed.snapshot().high_water, u64::MAX);
    mixed.seal().unwrap();
}

#[test]
fn snapshot_is_detached_and_objects_have_no_resource_drop() {
    let ledger = ResourceLedger::new(1, 2, 7, 10).unwrap();
    let before = ledger.snapshot();
    let mut local = before;
    local.state = LedgerState::Sealed;
    local.borrowed = 0;
    local.exit = 0;
    local.used = u64::MAX;
    local.pending = u64::MAX;
    local.reserved = 0;
    local.high_water = 0;
    local.limit = 0;
    assert_ne!(local, before);
    assert_eq!(ledger.snapshot(), before);
    assert!(!core::mem::needs_drop::<ResourceLedger>());
    assert!(!core::mem::needs_drop::<PendingCharge<'_>>());
    assert!(!core::mem::needs_drop::<LiveCharge<'_>>());
    if cfg!(debug_assertions) {
        fn show<T>(name: &str) {
            println!("layout {name}: size={} align={}", core::mem::size_of::<T>(), core::mem::align_of::<T>());
        }
        show::<ResourceLedger>("ResourceLedger");
        show::<LedgerSnapshot>("LedgerSnapshot");
        show::<PendingCharge<'_>>("PendingCharge");
        show::<LiveCharge<'_>>("LiveCharge");
    }
}

#[test]
fn independent_reference_covers_interleaving_seal_and_distinct_ledgers() {
    use reference_model::Step::*;
    reference_model::run(1, 2, 20, 30, &[
        Lock(0, 3), Lock(1, 4), Complete(0), Lock(2, 10), Lock(3, 1),
        Seal, Release(0), Cancel(1), Complete(2), Lock(3, 0), Lock(1, 7),
        // 两笔 Live 为 10 与 7；先释放 10 后，模型要求 U=E+7=9、P=0、H=20。
        // 此时仍不能 seal；再释放 7 后才允许正常封闭，不能把第一次 release 写成 U=E。
        Complete(1), Release(2), Seal, Release(1), Seal, Lock(0, 1), Seal,
    ]);
}

#[test]
fn independent_reference_retains_dropped_and_forgotten_responsibilities() {
    use reference_model::Step::*;
    reference_model::run(0, 0, 10, 10, &[
        Lock(0, 3), DropPending(0), Lock(1, 2), Complete(1), DropLive(1),
        Lock(2, 4), ForgetPending(2), Lock(3, 1), Complete(3), ForgetLive(3),
        Lock(0, 1), Seal,
    ]);
}
