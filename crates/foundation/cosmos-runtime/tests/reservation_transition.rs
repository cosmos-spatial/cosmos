use cosmos_foundation::ErrorCode;
use cosmos_memory::BufferLayout;
use cosmos_runtime::{BudgetedBuffer, LedgerState, ResourceLedger};

#[test]
fn extend_keeps_one_ledger_and_rejects_active_or_historical_dynamic_charges() {
    let ledger = ResourceLedger::new(0, 20, 20, 100).unwrap();
    let entry = ledger.snapshot();
    assert_eq!(entry.high_water, entry.reserved);
    assert_eq!(
        ledger.extend_preparation(10, 20, 29).unwrap_err().code,
        ErrorCode::BudgetExceeded
    );
    assert_eq!(
        ledger.extend_preparation(10, 20, 101).unwrap_err().code,
        ErrorCode::BudgetExceeded
    );
    assert_eq!(
        ledger
            .extend_preparation(10, 20, u64::MAX)
            .unwrap_err()
            .code,
        ErrorCode::BudgetExceeded
    );
    assert_eq!(
        ledger
            .extend_preparation(u64::MAX, 20, 20)
            .unwrap_err()
            .code,
        ErrorCode::RepresentationCapacityExceeded
    );
    assert_eq!(ledger.snapshot(), entry);

    ledger.extend_preparation(10, 20, 30).unwrap();
    let prepared = ledger.snapshot();
    assert_eq!(
        (
            prepared.borrowed,
            prepared.used,
            prepared.reserved,
            prepared.high_water
        ),
        (10, 20, 30, 30)
    );
    assert_eq!(
        ledger.extend_preparation(11, 20, 31).unwrap_err().code,
        ErrorCode::InternalInvariantViolation
    );
    assert_eq!(
        ledger.extend_preparation(10, 19, 30).unwrap_err().code,
        ErrorCode::InternalInvariantViolation
    );
    assert_eq!(ledger.snapshot(), prepared);

    ledger.extend_preparation(10, 25, 50).unwrap();
    let reserved = ledger.snapshot();
    assert_eq!(
        (
            reserved.borrowed,
            reserved.used,
            reserved.reserved,
            reserved.high_water
        ),
        (10, 25, 50, 35)
    );

    let pending = ledger.lock(3).unwrap();
    let locked = ledger.snapshot();
    assert_eq!(
        ledger.extend_preparation(10, 25, 60).unwrap_err().code,
        ErrorCode::InternalInvariantViolation
    );
    assert_eq!(ledger.snapshot(), locked);
    pending.cancel();

    let owner =
        BudgetedBuffer::<u8, _>::try_allocate(&ledger, BufferLayout::for_capacity(12).unwrap())
            .unwrap();
    let live = ledger.snapshot();
    assert_eq!(
        ledger.extend_preparation(10, 25, 60).unwrap_err().code,
        ErrorCode::InternalInvariantViolation
    );
    assert_eq!(ledger.snapshot(), live);
    drop(owner);

    let released = ledger.snapshot();
    assert_eq!(released.high_water, 47);
    assert_eq!(released.used, 25);
    assert_eq!(released.pending, 0);
    assert_eq!(released.reserved, 50);
    assert_eq!(
        ledger.extend_preparation(10, 25, 60).unwrap_err().code,
        ErrorCode::InternalInvariantViolation
    );
    assert_eq!(ledger.snapshot(), released);

    ledger.seal().unwrap();
    let sealed = ledger.snapshot();
    assert_eq!(sealed.state, LedgerState::Sealed);
    assert_eq!(
        ledger.extend_preparation(10, 25, 60).unwrap_err().code,
        ErrorCode::InternalInvariantViolation
    );
    assert_eq!(ledger.snapshot(), sealed);
}
