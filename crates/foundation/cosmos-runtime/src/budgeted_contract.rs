extern crate std;

use core::cell::Cell;
use core::mem::{align_of, size_of};
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer, OwnedBuffer, owned_allocation_control_size};
use crate::{LedgerSnapshot, LiveCharge, PendingCharge, ResourceLedger};
use super::{BudgetedBuffer, PendingGuard, ReleaseAfterOwner, cost, two_buffer_control_cost};

fn error<T>(result: Result<T>, code: ErrorCode) {
    match result {
        Ok(_) => panic!("预期错误{code:?}"),
        Err(error) => { assert_eq!(error.code, code); assert_eq!(error.stage, None); assert_eq!(error.input_index, None); }
    }
}

fn ledger(bytes: u64) -> ResourceLedger {
    let e = two_buffer_control_cost::<u32>().unwrap();
    ResourceLedger::new(0, e, e + bytes, e + bytes).unwrap()
}

#[test]
fn two_owners_move_swap_freeze_and_release_exact_charges() {
    let first_layout = BufferLayout::<u32>::for_capacity(4).unwrap();
    let second_layout = BufferLayout::<u32>::for_capacity(2).unwrap();
    let ledger = ledger(24);
    let e = ledger.snapshot().exit;
    let mut a = BudgetedBuffer::try_allocate(&ledger, first_layout).unwrap();
    let mut b = BudgetedBuffer::try_allocate(&ledger, second_layout).unwrap();
    a.loan().append(11).unwrap();
    b.loan().append(22).unwrap();
    assert_eq!(ledger.snapshot().used, e + 24);
    assert_eq!(ledger.snapshot().pending, 0);
    let high = ledger.snapshot().high_water;
    core::mem::swap(&mut a, &mut b);
    assert_eq!(a.capacity(), 2);
    assert_eq!(a.as_slice(), &[22]);
    assert_eq!(b.as_slice(), &[11]);
    assert_eq!(b.allocation_bytes(), 16);
    assert_eq!(ledger.snapshot().used, e + 24);
    let mut moved = b;
    let mut loan = moved.loan();
    loan.append(33).unwrap();
    core::mem::forget(loan);
    assert_eq!(moved.len(), 2);
    assert_eq!(moved.read(1).unwrap(), 33);
    moved.loan().truncate(1).unwrap();
    assert_eq!(ledger.snapshot().used, e + 24);
    let mut returned = match moved.freeze(2) {
        Err((failure, owner)) => { error::<()>(Err(failure), ErrorCode::InternalInvariantViolation); owner }
        Ok(_) => panic!("长度不符不得封存"),
    };
    assert_eq!(returned.as_slice(), &[11]);
    returned.loan().append(44).unwrap();
    let frozen = match returned.freeze(2) { Ok(value) => value, Err(_) => panic!("应完整封存") };
    assert_eq!(frozen.as_slice(), &[11, 44]);
    assert_eq!(ledger.snapshot().used, e + 24);
    error(ledger.seal(), ErrorCode::InternalInvariantViolation);
    drop(a);
    assert_eq!(ledger.snapshot().used, e + 16);
    assert_eq!(ledger.snapshot().high_water, high);
    drop(frozen);
    assert_eq!(ledger.snapshot().used, e);
    assert_eq!(ledger.snapshot().high_water, high);
    ledger.seal().unwrap();
    assert_eq!(ledger.snapshot().used, e);
}

#[test]
fn budget_and_sealed_rejections_never_enter_memory() {
    let ledger = ledger(7);
    let before = ledger.snapshot();
    let calls = Cell::new(0);
    let layout = BufferLayout::<u32>::for_capacity(2).unwrap();
    error(BudgetedBuffer::allocate_with(&ledger, layout, |layout| {
        calls.set(calls.get() + 1); OwnedBuffer::try_allocate(layout)
    }), ErrorCode::BudgetExceeded);
    assert_eq!(calls.get(), 0);
    assert_eq!(ledger.snapshot(), before);
    // 尺寸先于Runtime入口形成；拒绝时完整账目和Memory调用数保持。
    error(BufferLayout::<u32>::for_capacity(u64::MAX), ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(ledger.snapshot(), before);
    assert_eq!(calls.get(), 0);
    ledger.seal().unwrap();
    for count in [0, 1] {
        let before = ledger.snapshot();
        error(BudgetedBuffer::allocate_with(&ledger, BufferLayout::<u32>::for_capacity(count).unwrap(), |layout| {
            calls.set(calls.get() + 1); OwnedBuffer::try_allocate(layout)
        }), ErrorCode::InternalInvariantViolation);
        assert_eq!(ledger.snapshot(), before);
        assert_eq!(calls.get(), 0);
    }
}

#[test]
fn allocation_failure_uses_shared_settlement_and_cancels_pending() {
    let ledger = ledger(8);
    let before = ledger.snapshot();
    let calls = Cell::new(0);
    error(BudgetedBuffer::allocate_with(&ledger, BufferLayout::<u32>::for_capacity(2).unwrap(), |_| {
        calls.set(calls.get() + 1);
        assert_eq!(ledger.snapshot().pending, 8);
        assert_eq!(ledger.snapshot().used, before.used);
        Err(Error::new(ErrorCode::AllocationFailed))
    }), ErrorCode::AllocationFailed);
    assert_eq!(calls.get(), 1);
    let after = ledger.snapshot();
    assert_eq!(after.pending, 0);
    assert_eq!(after.used, before.used);
    assert_eq!(after.high_water, before.used + 8);
    ledger.seal().unwrap();
}

#[test]
fn zero_keeps_control_coverage_and_binds_open_ledger() {
    let ledger = ledger(0);
    let before = ledger.snapshot();
    let mut zero = BudgetedBuffer::try_allocate(&ledger, BufferLayout::<u32>::for_capacity(0).unwrap()).unwrap();
    assert!(zero.is_empty());
    assert_eq!(zero.allocation_bytes(), 0);
    zero.loan().fill_to(0, 1, CancellationToken::empty()).unwrap();
    assert_eq!(ledger.snapshot(), before);
    let zero = match zero.freeze(0) { Ok(value) => value, Err(_) => panic!("零长度应封存") };
    ledger.seal().unwrap();
    assert_eq!(ledger.snapshot().used, before.exit);
    drop(zero);
    assert_eq!(ledger.snapshot().used, before.exit);
    assert!(before.exit > 0);
}

#[test]
fn cancellation_controlled_error_and_downstream_unwind_restore_e() {
    let ledger = ledger(16);
    let e = ledger.snapshot().exit;
    let state = CancellationState::new();
    let cancelled = || -> Result<()> {
        let mut owner = BudgetedBuffer::try_allocate(&ledger, BufferLayout::<u32>::for_capacity(4)?)?;
        owner.loan().append(5)?;
        state.request_cancel();
        owner.loan().fill_to(4, 9, state.token())?;
        Ok(())
    };
    error(cancelled(), ErrorCode::Cancelled);
    assert_eq!(ledger.snapshot().used, e);
    let controlled = || -> Result<()> {
        let mut owner = BudgetedBuffer::try_allocate(&ledger, BufferLayout::<u32>::for_capacity(4)?)?;
        owner.loan().append(7)?;
        Err(Error::new(ErrorCode::InternalInvariantViolation))
    };
    error(controlled(), ErrorCode::InternalInvariantViolation);
    assert_eq!(ledger.snapshot().used, e);
    let unwind = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut owner = BudgetedBuffer::try_allocate(&ledger, BufferLayout::<u32>::for_capacity(4).unwrap()).unwrap();
        owner.loan().append(11).unwrap();
        std::panic!("仅测试下游unwind，不是生产主动panic");
    }));
    assert!(unwind.is_err());
    assert_eq!(ledger.snapshot().used, e);
    assert_eq!(ledger.snapshot().pending, 0);
    ledger.seal().unwrap();
}

#[test]
fn control_cost_matches_independent_u128_formula_and_checked_overflow() {
    fn s<T>() -> u128 { size_of::<T>() as u128 }
    let d = s::<ResourceLedger>(); let j = s::<LedgerSnapshot>(); let x = s::<BufferLayout<u32>>();
    let o = s::<OwnedBuffer<u32, Building>>().max(s::<OwnedBuffer<u32, Frozen>>());
    let w = s::<BudgetedBuffer<'_, u32, Building>>().max(s::<BudgetedBuffer<'_, u32, Frozen>>());
    let l = s::<LoanBuffer<'_, u32>>(); let v = s::<LiveCharge<'_>>();
    let g = s::<PendingGuard<'_>>(); let r = s::<ReleaseAfterOwner<'_>>();
    let a = owned_allocation_control_size::<u32>() as u128; let z = s::<Error>();
    let entry = d + 2*x + s::<CancellationToken<'_>>() + 2*z + 4*s::<u64>();
    let allocate = 2*x + s::<Result<PendingCharge<'_>>>() + g + a + o + s::<Result<OwnedBuffer<u32, Building>>>() + v + r + s::<Result<BudgetedBuffer<'_, u32, Building>>>() + 2*d + j + 2*z + 4*s::<u64>() + 2*s::<usize>();
    let freeze = o + r + s::<core::result::Result<OwnedBuffer<u32, Frozen>, (Error, OwnedBuffer<u32, Building>)>>() + s::<core::result::Result<BudgetedBuffer<'_, u32, Frozen>, (Error, BudgetedBuffer<'_, u32, Building>)>>() + 2*z + 2*s::<usize>();
    let release = a + x + v + s::<Option<LiveCharge<'_>>>() + 2*d + j;
    let expected = entry + 2*w + l + allocate.max(freeze).max(release);
    assert_eq!(two_buffer_control_cost::<u32>().unwrap() as u128, expected);
    assert!(two_buffer_control_cost::<u8>().unwrap() > 0);
    assert!(two_buffer_control_cost::<u64>().unwrap() > 0);
    cost::checked_cost_overflow();
    std::println!("控制成本: C_entry={entry} C_allocate={allocate} C_freeze={freeze} C_release={release} E_min={expected}");
    fn show<T>(name: &str) { std::println!("{name}: size={} align={}", size_of::<T>(), align_of::<T>()); }
    show::<ResourceLedger>("D"); show::<LedgerSnapshot>("J"); show::<BufferLayout<u32>>("X");
    show::<OwnedBuffer<u32, Building>>("O_Building"); show::<OwnedBuffer<u32, Frozen>>("O_Frozen");
    show::<BudgetedBuffer<'_, u32, Building>>("W_Building"); show::<BudgetedBuffer<'_, u32, Frozen>>("W_Frozen");
    show::<LoanBuffer<'_, u32>>("L"); show::<PendingCharge<'_>>("P"); show::<LiveCharge<'_>>("V");
    show::<PendingGuard<'_>>("G"); show::<ReleaseAfterOwner<'_>>("R"); show::<Result<PendingCharge<'_>>>("MP");
    show::<Result<OwnedBuffer<u32, Building>>>("MO"); show::<Result<BudgetedBuffer<'_, u32, Building>>>("RO");
    show::<core::result::Result<OwnedBuffer<u32, Frozen>, (Error, OwnedBuffer<u32, Building>)>>("MF");
    show::<core::result::Result<BudgetedBuffer<'_, u32, Frozen>, (Error, BudgetedBuffer<'_, u32, Building>)>>("RF");
    show::<Error>("Z"); show::<Option<LiveCharge<'_>>>("OptionLive");
}
