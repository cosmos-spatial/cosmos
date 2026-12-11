extern crate std;
use cosmos_foundation::ErrorCode;
use crate::{ResourceLedger, LedgerState};

#[test]
fn equal_numeric_ledgers_reject_foreign_receipt_and_keep_all_sources() {
    let a = ResourceLedger::new(1,2,100,100).unwrap();
    let b = ResourceLedger::new(1,2,100,100).unwrap();
    // 只建立数值责任，不取得真实块；失败后仍可按原数值路径消费。
    let mut ap = Some(a.lock(8).unwrap().complete()); let mut ac = Some(a.lock(40).unwrap().complete());
    let mut bp = Some(b.lock(8).unwrap().complete()); let mut bc = Some(b.lock(40).unwrap().complete());
    let before_a = a.snapshot(); let before_b = b.snapshot(); assert_eq!(before_a,before_b);
    assert_eq!(a.close_with_result(&mut ap,&mut bc).unwrap_err().code,ErrorCode::InternalInvariantViolation);
    assert_eq!(a.snapshot(),before_a); assert_eq!(b.snapshot(),before_b);
    assert_eq!(ap.as_ref().unwrap().bytes(),8); assert_eq!(bc.as_ref().unwrap().bytes(),40);
    assert_eq!(ac.as_ref().unwrap().bytes(),40); assert_eq!(bp.as_ref().unwrap().bytes(),8);
    assert_eq!(a.close_with_result(&mut bp,&mut ac).unwrap_err().code,ErrorCode::InternalInvariantViolation);
    assert_eq!(a.snapshot(),before_a); assert_eq!(b.snapshot(),before_b);
    ap.take().unwrap().release(); ac.take().unwrap().release();
    bp.take().unwrap().release(); bc.take().unwrap().release();
    a.seal().unwrap(); b.seal().unwrap();
}

#[test]
fn absent_control_rejects_without_consuming_payload() {
    let ledger = ResourceLedger::new(0,3,100,100).unwrap();
    let mut payload = Some(ledger.lock(8).unwrap().complete()); let mut control = None;
    let before = ledger.snapshot();
    assert_eq!(ledger.close_with_result(&mut payload,&mut control).unwrap_err().code,ErrorCode::InternalInvariantViolation);
    assert_eq!(ledger.snapshot(),before); assert_eq!(payload.as_ref().unwrap().bytes(),8); assert!(control.is_none());
    payload.take().unwrap().release(); ledger.seal().unwrap();
    assert_eq!(ledger.snapshot().state,LedgerState::Sealed);
}
