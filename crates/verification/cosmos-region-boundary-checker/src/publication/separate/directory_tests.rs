use super::{Merge, seek};
use cosmos_foundation::{CancellationToken, ErrorCode};
use cosmos_runtime::ResourceLedger;

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

fn ledger() -> ResourceLedger { ResourceLedger::new(0, 8192, 65536, 65536).unwrap() }

#[test]
fn point_seek_preserves_both_roles_and_skips_unchanged_ranges() {
    let large: [usize; 200] = core::array::from_fn(|i| 2 * (i + 1));
    let small = [1, 197, 399, 401];
    for (inputs, big) in [([large.as_slice(), small.as_slice()], 0), ([small.as_slice(), large.as_slice()], 1)] {
        assert_eq!(seek::large_role(inputs.map(<[usize]>::len)), Some(big));
        let account = ledger();
        let mut calls = 0;
        let order = Merge::build(inputs.map(<[usize]>::len), &account, CANCEL, true, |i, j| {
            calls += 1;
            Ok(inputs[0][i].cmp(&inputs[1][j]))
        }).unwrap();
        let reference = Merge::new(inputs.map(<[usize]>::len), &account, CANCEL,
            |i, j| Ok(inputs[0][i].cmp(&inputs[1][j]))).unwrap();
        assert!(calls > 0 && calls < 48);
        for (id, (&a, &b)) in order.origins().iter().zip(reference.origins()).enumerate() {
            assert_eq!([a.side, a.index], [b.side, b.index]);
            assert_eq!(order.number(a).unwrap(), id);
        }
        drop(order);
        drop(reference);
        account.seal().unwrap();
    }
}

#[test]
fn point_seek_rejects_actual_equal_keys_at_each_end() {
    let large: [usize; 200] = core::array::from_fn(|i| 2 * (i + 1));
    for same in [large[0], large[large.len() - 1]] {
        let small = [same];
        for inputs in [[large.as_slice(), small.as_slice()], [small.as_slice(), large.as_slice()]] {
            let account = ledger();
            let error = Merge::build(inputs.map(<[usize]>::len), &account, CANCEL, true,
                |i, j| Ok(inputs[0][i].cmp(&inputs[1][j]))).err().unwrap();
            assert_eq!(error.code, ErrorCode::CandidateRejected);
            account.seal().unwrap();
        }
    }
}
