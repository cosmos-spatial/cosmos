use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_numeric::{IntegerSign, RationalSlot, RationalWorkspace, radical_rebase_capacity, radical_rebase_factor};

#[allow(dead_code)]
mod rational_operations_support;
use rational_operations_support::{Input, Storage, assert_parts};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn ratio_is_exact_for_rebased_roots_and_reports_different_fields() {
    for (source, target, expected) in [
        ((27, 2), (6, 1), Some((3, 2))),
        ((6, 1), (27, 2), Some((2, 3))),
        ((8, 1), (8, 1), Some((1, 1))),
        ((4, 1), (9, 1), Some((2, 3))),
        ((2, 1), (3, 1), None),
        ((1, 3), (1, 1), None),
    ] {
        let mut source = Input::small(source.0, source.1);
        let mut target = Input::small(target.0, target.1);
        let source = source.view();
        let target = target.view();
        let cap = radical_rebase_capacity(&source, &target).unwrap();
        let mut storage = Storage::new(&cap);
        let [mut ratio_n, mut ratio_d] = [storage.n.clone(), storage.d.clone()];
        let Storage { n, d, work } = &mut storage;
        let [r0, r1, r2, r3, r4, r5, r6, r7] = work;
        let result = radical_rebase_factor(&source, &target, n, d,
            RationalSlot { numerator: &mut ratio_n, denominator: &mut ratio_d },
            RationalWorkspace { r0, r1, r2, r3, r4, r5, r6, r7 }, &cap, TOKEN).unwrap();
        ratio_n.fill(0);
        ratio_d.fill(0);
        work.iter_mut().for_each(|slot| slot.fill(0));
        match expected {
            Some((num, den)) => assert_parts(&result.unwrap(), &[num], IntegerSign::Positive, &[den]),
            None => assert!(result.is_none()),
        }
    }
}

#[test]
fn full_width_rebase_and_preflight_failures_preserve_private_outputs() {
    // source = 2*(2^64)^2，target = 2，比例恰为 2^64。
    let mut source = Input::new(&[0, 0, 0, 0, 2], IntegerSign::Positive, &[1]);
    let mut target = Input::small(2, 1);
    let mut zero = Input::small(0, 1);
    let mut negative = Input::small(-2, 1);
    let (source, target, zero, negative) = (source.view(), target.view(), zero.view(), negative.view());
    let cap = radical_rebase_capacity(&source, &target).unwrap();
    let narrow = radical_rebase_capacity(&target, &target).unwrap();
    let mut storage = Storage::new(&cap);
    let before = storage.snapshot();
    let [mut rn, mut rd] = [storage.n.clone(), storage.d.clone()];
    let state = CancellationState::new();
    state.request_cancel();
    for (left, right, capacity, n_trim, ratio_trim, token, expected) in [
        (&source, &zero, &cap, 0, 0, state.token(), ErrorCode::Cancelled),
        (&source, &zero, &cap, 0, 0, TOKEN, ErrorCode::ContractMismatch),
        (&negative, &target, &cap, 0, 0, TOKEN, ErrorCode::ContractMismatch),
        (&source, &target, &narrow, 0, 0, TOKEN, ErrorCode::InternalInvariantViolation),
        (&source, &target, &cap, 1, 0, TOKEN, ErrorCode::InternalInvariantViolation),
        (&source, &target, &cap, 0, 1, TOKEN, ErrorCode::InternalInvariantViolation),
    ] {
        let (n, d, work) = storage.parts();
        let (n_len, ratio_len) = (n.len() - n_trim, rn.len() - ratio_trim);
        let ratio = RationalSlot { numerator: &mut rn[..ratio_len], denominator: &mut rd };
        let error = radical_rebase_factor(left, right, &mut n[..n_len], d, ratio, work, capacity, token).err().unwrap();
        assert_eq!(error.code, expected);
        assert_eq!(storage.snapshot(), before);
        assert_eq!((&rn, &rd), (&before.0, &before.1));
    }
    let (n, d, work) = storage.parts();
    let ratio = RationalSlot { numerator: &mut rn, denominator: &mut rd };
    let factor = radical_rebase_factor(&source, &target, n, d, ratio, work, &cap, TOKEN).unwrap().unwrap();
    assert_parts(&factor, &[0, 0, 1], IntegerSign::Positive, &[1]);
}
