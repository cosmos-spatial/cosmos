use core::cell::Cell;
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode};
use cosmos_memory::{BufferElement, BufferLayout, Building, OwnedBuffer};
use crate::{BudgetedBuffer, ResourceLedger, compact_control_cost};
use super::{copy_step};

fn failure<'a,T: BufferElement>(value: core::result::Result<BudgetedBuffer<'a,T,Building>,(Error,BudgetedBuffer<'a,T,Building>)>, code: ErrorCode) -> BudgetedBuffer<'a,T,Building> {
    let (error,owner) = value.err().expect("必须返回原owner和错误");
    assert_eq!(error.code,code); assert_eq!(error.stage,None); assert_eq!(error.input_index,None);
    owner
}

#[test]
fn compact_capacity_empty_sealed_zero_and_entry_cancel_boundaries() {
    let e = compact_control_cost::<u32>().unwrap();
    let full_layout = BufferLayout::for_capacity(2).unwrap();
    let empty_layout = BufferLayout::for_capacity(4).unwrap();
    let zero_layout = BufferLayout::for_capacity(0).unwrap();
    let ledger = ResourceLedger::new(0,e,e+24,e+24).unwrap();
    let mut full = BudgetedBuffer::<u32,_>::try_allocate(&ledger,full_layout).unwrap();
    full.loan().append(3).unwrap(); full.loan().append(7).unwrap();
    let calls = Cell::new(0);
    let before = ledger.snapshot();
    let full = full.compact_with(CancellationToken::empty(),|_| { calls.set(calls.get()+1); Err(Error::new(ErrorCode::AllocationFailed)) }).ok().unwrap();
    assert_eq!(calls.get(),0); assert_eq!(ledger.snapshot(),before);
    assert_eq!(full.as_slice(),&[3,7]); assert_eq!(full.capacity(),2);
    let state = CancellationState::new(); state.request_cancel();
    let full = failure(full.try_compact(state.token()),ErrorCode::Cancelled);
    assert_eq!(full.as_slice(),&[3,7]); drop(full);
    let empty = BudgetedBuffer::<u32,_>::try_allocate(&ledger,empty_layout).unwrap();
    let zero = empty.try_compact(CancellationToken::empty()).ok().unwrap();
    assert_eq!(zero.capacity(),0); assert_eq!(zero.len(),0); assert_eq!(ledger.snapshot().used,e);
    assert!(core::ptr::eq(zero.release.ledger,&ledger)); drop(zero);
    let zero = BudgetedBuffer::<u32,_>::try_allocate(&ledger,zero_layout).unwrap();
    ledger.seal().unwrap();
    let sealed = ledger.snapshot();
    let zero = zero.try_compact(CancellationToken::empty()).ok().unwrap();
    assert!(core::ptr::eq(zero.release.ledger,&ledger)); assert_eq!(ledger.snapshot(),sealed);
    let zero = failure(zero.try_compact(state.token()),ErrorCode::Cancelled);
    assert_eq!(zero.capacity(),0); assert!(core::ptr::eq(zero.release.ledger,&ledger));
    drop(zero); assert_eq!(ledger.snapshot(),sealed);
}

#[test]
fn compact_three_element_types_preserve_order_and_exact_new_charge() {
    fn run<T:BufferElement+PartialEq+core::fmt::Debug>(values: &[T]) {
        let e = compact_control_cost::<T>().unwrap();
        let old_layout = BufferLayout::<T>::for_capacity(5).unwrap();
        let new_layout = BufferLayout::<T>::for_capacity(3).unwrap();
        let payload = old_layout.allocation_bytes()+new_layout.allocation_bytes();
        let ledger = ResourceLedger::new(0,e,e+payload,e+payload).unwrap();
        let mut owner = BudgetedBuffer::try_allocate(&ledger,old_layout).unwrap();
        for &value in values { owner.loan().append(value).unwrap(); }
        let compact = owner.try_compact(CancellationToken::empty()).ok().unwrap();
        assert_eq!(compact.as_slice(),values); assert_eq!(compact.capacity(),values.len());
        assert_eq!(compact.allocation_bytes(),new_layout.allocation_bytes());
        assert_eq!(ledger.snapshot().used,e+new_layout.allocation_bytes());
        assert_eq!(ledger.snapshot().pending,0); assert_eq!(ledger.snapshot().high_water,e+payload);
        assert!(core::ptr::eq(compact.release.ledger,&ledger));
        drop(compact); assert_eq!(ledger.snapshot().used,e); ledger.seal().unwrap();
    }
    run(&[9u8,1,7]); run(&[9u32,1,7]); run(&[9u64,1,7]);
}

#[test]
fn compact_budget_and_simulated_null_keep_original_and_settlement_history() {
    let e = compact_control_cost::<u32>().unwrap();
    let layout = BufferLayout::<u32>::for_capacity(4).unwrap();
    let ledger = ResourceLedger::new(0,e,e+16,e+16).unwrap();
    let mut owner = BudgetedBuffer::try_allocate(&ledger,layout).unwrap();
    owner.loan().append(11).unwrap(); owner.loan().append(22).unwrap();
    let before = ledger.snapshot(); let calls = Cell::new(0);
    let owner = failure(owner.compact_with(CancellationToken::empty(),|layout| { calls.set(calls.get()+1); OwnedBuffer::try_allocate(layout) }),ErrorCode::BudgetExceeded);
    assert_eq!(calls.get(),0); assert_eq!(ledger.snapshot(),before);
    assert_eq!(owner.as_slice(),&[11,22]); assert_eq!(owner.len(),2); assert_eq!(owner.capacity(),4);
    assert!(core::ptr::eq(owner.release.ledger,&ledger)); drop(owner); ledger.seal().unwrap();

    let ledger = ResourceLedger::new(0,e,e+24,e+24).unwrap();
    let mut owner = BudgetedBuffer::try_allocate(&ledger,layout).unwrap();
    owner.loan().append(11).unwrap(); owner.loan().append(22).unwrap();
    let owner = failure(owner.compact_with(CancellationToken::empty(),|_| {
        calls.set(calls.get()+1);
        assert_eq!(ledger.snapshot().used,e+16); assert_eq!(ledger.snapshot().pending,8);
        Err(Error::new(ErrorCode::AllocationFailed))
    }),ErrorCode::AllocationFailed);
    assert_eq!(calls.get(),1); assert_eq!(owner.as_slice(),&[11,22]);
    assert_eq!(owner.len(),2); assert_eq!(owner.capacity(),4);
    assert!(core::ptr::eq(owner.release.ledger,&ledger));
    assert_eq!(ledger.snapshot().pending,0); assert_eq!(ledger.snapshot().used,e+16);
    assert_eq!(ledger.snapshot().high_water,e+24);
    let compact = owner.try_compact(CancellationToken::empty()).ok().unwrap();
    assert_eq!(compact.as_slice(),&[11,22]); drop(compact);
    assert_eq!(ledger.snapshot().used,e); assert_eq!(ledger.snapshot().high_water,e+24); ledger.seal().unwrap();
}

#[test]
fn compact_cancel_after_256_releases_new_before_return_and_retry_preserves_values() {
    let e = compact_control_cost::<u64>().unwrap();
    let old_layout = BufferLayout::<u64>::for_capacity(400).unwrap();
    let new_layout = BufferLayout::<u64>::for_capacity(300).unwrap();
    let ledger = ResourceLedger::new(0,e,e+5600,e+5600).unwrap();
    let mut old = BudgetedBuffer::try_allocate(&ledger,old_layout).unwrap();
    for index in 0..300 { old.loan().append(index).unwrap(); }
    let mut new = BudgetedBuffer::try_allocate(&ledger,new_layout).unwrap();
    copy_step(old.as_slice(),&mut new.loan(),CancellationToken::empty()).unwrap();
    assert_eq!(new.len(),256); assert_eq!(ledger.snapshot().used,e+5600);
    let state = CancellationState::new(); state.request_cancel();
    let old = failure(old.complete_copy(new,state.token()),ErrorCode::Cancelled);
    // 返回发生前新owner已经完整Drop，故这里只剩原完整容量的费用。
    assert_eq!(ledger.snapshot().used,e+3200); assert_eq!(ledger.snapshot().pending,0);
    assert_eq!(ledger.snapshot().high_water,e+5600);
    assert_eq!(old.len(),300); assert_eq!(old.capacity(),400);
    for index in 0..300 { assert_eq!(old.read(index).unwrap(),index as u64); }
    let compact = old.try_compact(CancellationToken::empty()).ok().unwrap();
    assert_eq!(compact.capacity(),300); assert_eq!(ledger.snapshot().used,e+2400);
    for index in 0..300 { assert_eq!(compact.read(index).unwrap(),index as u64); }
    drop(compact); assert_eq!(ledger.snapshot().used,e); assert_eq!(ledger.snapshot().high_water,e+5600);
    ledger.seal().unwrap();
}

#[test]
fn compact_finished_last_segment_does_not_poll_cancel_again() {
    let e = compact_control_cost::<u32>().unwrap();
    let old_layout = BufferLayout::<u32>::for_capacity(5).unwrap();
    let new_layout = BufferLayout::<u32>::for_capacity(3).unwrap();
    let ledger = ResourceLedger::new(0,e,e+32,e+32).unwrap();
    let mut old = BudgetedBuffer::try_allocate(&ledger,old_layout).unwrap();
    for value in [8,3,5] { old.loan().append(value).unwrap(); }
    let mut new = BudgetedBuffer::try_allocate(&ledger,new_layout).unwrap();
    copy_step(old.as_slice(),&mut new.loan(),CancellationToken::empty()).unwrap();
    assert_eq!(new.len(),3);
    let state = CancellationState::new(); state.request_cancel();
    let compact = old.complete_copy(new,state.token()).ok().unwrap();
    assert_eq!(compact.as_slice(),&[8,3,5]); assert_eq!(ledger.snapshot().used,e+12);
    drop(compact); assert_eq!(ledger.snapshot().used,e); assert_eq!(ledger.snapshot().high_water,e+32);
    ledger.seal().unwrap();
}
