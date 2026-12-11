mod borrowed;

use super::{arena::Arena, scalar::Scalar};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_runtime::ResourceLedger;
use core::cmp::Ordering::{Equal, Greater, Less};

#[test]
fn dependent_positive_roots_and_zero_root_use_their_real_branches() {
    let ledger = ResourceLedger::new(0, 16_384, 4_000_000, 4_000_000).unwrap();
    {
        let mut w = Arena::new(&ledger, CancellationToken::empty()).unwrap();
        let two = Scalar::integer(&mut w, 2).unwrap();
        let eight = Scalar::integer(&mut w, 8).unwrap();
        let root_two = two.sqrt(&mut w).unwrap();
        let root_eight = eight.sqrt(&mut w).unwrap();
        let multiple = root_two.mul(&mut w, two).unwrap();
        let zero = root_eight.sub(&mut w, multiple).unwrap();
        assert_eq!(zero.range(&w).unwrap().compare(super::range::Range::ZERO), None);
        assert_eq!(zero.sign(&mut w).unwrap(), Equal);

        // 零根由相依根形成。以形式扩域中的非零量求逆会产生错误；真零必须被拒绝。
        let zero_root = zero.square(&mut w).unwrap().sqrt(&mut w).unwrap();
        assert_eq!(zero_root.sign(&mut w).unwrap(), Equal);
        assert_eq!(Scalar::ONE.div(&mut w, zero_root).err().unwrap().code, ErrorCode::CandidateRejected);
        let negative = root_two.neg(&mut w).unwrap();
        let inverse = Scalar::ONE.div(&mut w, negative).unwrap();
        assert_eq!(inverse.sign(&mut w).unwrap(), Less);
        let minus_one = Scalar::integer(&mut w, -1).unwrap();
        assert_eq!(inverse.compare(&mut w, minus_one).unwrap(), Greater);
    }
    ledger.seal().unwrap();
}

#[test]
fn exact_arena_budget_and_cancellation_do_not_retain_a_debit() {
    let ledger = ResourceLedger::new(0, 0, 1, 1).unwrap();
    assert_eq!(Arena::new(&ledger, CancellationToken::empty()).err().unwrap().code, ErrorCode::BudgetExceeded);
    assert_eq!(ledger.snapshot().used, 0);
    assert_eq!(ledger.snapshot().pending, 0);
    ledger.seal().unwrap();

    let cancelled = CancellationState::new();
    cancelled.request_cancel();
    let ledger = ResourceLedger::new(0, 0, 1_000_000, 1_000_000).unwrap();
    assert_eq!(Arena::new(&ledger, cancelled.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(ledger.snapshot().used, 0);
    assert_eq!(ledger.snapshot().pending, 0);
    ledger.seal().unwrap();
}
