use core::mem;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use crate::{Bitmap, BufferLayout, Dirty, MarkOutcome, OwnedBuffer};

fn dirty<'a>(owner: &'a mut OwnedBuffer<u8, crate::Building>, bits: u64) -> Bitmap<'a, Dirty> {
    Bitmap::prepare(owner.loan(), bits).ok().unwrap()
}

#[test]
fn bit_boundaries_first_repeat_tail_and_empty() {
    for bits in [0, 1, 7, 8, 9] {
        let mut owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(2).unwrap()).unwrap();
        owner.loan().fill_to(2, u8::MAX, CancellationToken::empty()).unwrap();
        let mut ready = dirty(&mut owner, bits).reset(CancellationToken::empty()).ok().unwrap();
        assert_eq!(ready.len(), bits);
        assert_eq!(ready.is_empty(), bits == 0);
        assert_eq!(ready.all_marked(CancellationToken::empty()).unwrap(), bits == 0);
        for bit in 0..bits {
            assert!(!ready.test(bit).unwrap());
            assert_eq!(ready.mark(bit).unwrap(), MarkOutcome::FirstMarked);
            assert_eq!(ready.mark(bit).unwrap(), MarkOutcome::AlreadyMarked);
            assert!(ready.test(bit).unwrap());
        }
        assert!(ready.all_marked(CancellationToken::empty()).unwrap());
        assert_eq!(ready.test(bits).unwrap_err().code, ErrorCode::InternalInvariantViolation);
        assert_eq!(ready.mark(bits).unwrap_err().code, ErrorCode::InternalInvariantViolation);
        drop(ready);
        assert_eq!(owner.len(), (bits / 8 + u64::from(bits % 8 != 0)) as usize);
    }
}

#[test]
fn prepare_and_restart_failure_preserve_original_prefix_and_ready() {
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(2).unwrap()).unwrap();
    owner.loan().append(0x5a).unwrap();
    let (error, loan) = match Bitmap::prepare(owner.loan(), 17) { Err(value) => value, Ok(_) => panic!("容量不足必须失败") };
    assert_eq!(error.code, ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(loan.as_slice(), &[0x5a]);
    assert_eq!(loan.len(), 1);
    drop(loan);
    let mut ready = dirty(&mut owner, 9).reset(CancellationToken::empty()).ok().unwrap();
    ready.mark(8).unwrap();
    let (error, ready) = match ready.restart(17) { Err(value) => value, Ok(_) => panic!("不得丢失原Ready") };
    assert_eq!(error.code, ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(ready.len(), 9);
    assert!(ready.test(8).unwrap());
    let small = ready.restart(1).ok().unwrap().reset(CancellationToken::empty()).ok().unwrap();
    let expanded = small.restart(9).ok().unwrap().reset(CancellationToken::empty()).ok().unwrap();
    assert!(!expanded.test(8).unwrap());
    assert!(!expanded.test(0).unwrap());
}

#[test]
fn reset_partial_cancel_retry_and_forget_keep_owner_fact() {
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(300).unwrap()).unwrap();
    let mut bitmap = dirty(&mut owner, 2400);
    let mut cursor = 0;
    bitmap.reset_step(&mut cursor, CancellationToken::empty()).unwrap();
    assert_eq!(cursor, 256);
    assert_eq!(bitmap.loan.len(), 256);
    let state = CancellationState::new();
    state.request_cancel();
    assert_eq!(bitmap.reset_step(&mut cursor, state.token()).unwrap_err().code, ErrorCode::Cancelled);
    let (error, bitmap) = match bitmap.reset(state.token()) { Err(value) => value, Ok(_) => panic!("取消不能产生Ready") };
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert_eq!(bitmap.loan.len(), 256);
    mem::forget(bitmap);
    assert_eq!(owner.len(), 256);
    assert!(owner.as_slice().iter().all(|&value| value == 0));
    let ready = dirty(&mut owner, 2400).reset(CancellationToken::empty()).ok().unwrap();
    assert!(!ready.all_marked(CancellationToken::empty()).unwrap());
    mem::forget(ready);
    assert_eq!(owner.len(), 300);
}

#[test]
fn scan_partial_cancel_preserves_ready_and_all_original_marks() {
    let mut owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(300).unwrap()).unwrap();
    let mut ready = dirty(&mut owner, 2399).reset(CancellationToken::empty()).ok().unwrap();
    for bit in 0..2399 { ready.mark(bit).unwrap(); }
    let mut cursor = 0;
    assert!(ready.scan_step(&mut cursor, CancellationToken::empty()).unwrap());
    assert_eq!(cursor, 256);
    let state = CancellationState::new();
    state.request_cancel();
    assert_eq!(ready.scan_step(&mut cursor, state.token()).unwrap_err().code, ErrorCode::Cancelled);
    assert_eq!(cursor, 256);
    assert_eq!(ready.all_marked(state.token()).unwrap_err().code, ErrorCode::Cancelled);
    assert!(ready.test(0).unwrap());
    assert!(ready.test(2398).unwrap());
    assert!(ready.all_marked(CancellationToken::empty()).unwrap());
    let empty = ready.restart(0).ok().unwrap().reset(CancellationToken::empty()).ok().unwrap();
    assert_eq!(empty.all_marked(state.token()).unwrap_err().code, ErrorCode::Cancelled);
    let (error, _) = match empty.reset(state.token()) { Err(value) => value, Ok(_) => panic!("零位入口取消仍须失败") };
    assert_eq!(error.code, ErrorCode::Cancelled);
}
