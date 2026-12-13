use super::{Operation, audit::Tally, compose::Composition};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::ResourceLedger;

const EMPTY: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn both_sparse_states_match_direct_evaluation_after_each_change() -> Result<()> {
    use Operation::*;
    let ledger = ResourceLedger::new(0, 0, 1_048_576, 1_048_576)?;
    let all = [Intersection, Difference, SymmetricDifference, Union];
    // 种子之后的三个位置取全部操作组合。格雷码每步跨一份边界，走遍全部面成员。
    for i in 0..64 {
        let ops = [Union, all[i & 3], all[(i >> 2) & 3], all[i >> 4]];
        let mut tree = Composition::new(&ops, &ledger, EMPTY)?;
        let mut audit = Tally::new(&ops, &ledger, EMPTY)?;
        let mut last = 0usize;
        for mask in 0..=16usize {
            let now = if mask == 16 { 0 } else { mask ^ (mask >> 1) };
            if now != last {
                let changed = now ^ last;
                assert_eq!(changed.count_ones(), 1);
                let pos = changed.trailing_zeros() as usize;
                tree.flip(pos)?;
                audit.flip(pos)?;
            }
            let mut expected = false;
            let mut writer = super::NONE;
            for (j, &op) in ops.iter().enumerate() {
                let inside = now & (1 << j) != 0;
                if matches!((op, inside), (Union | Difference, true) | (Intersection, false)) { writer = j; }
                expected = match op {
                    Union => expected || inside,
                    Intersection => expected && inside,
                    Difference => expected && !inside,
                    SymmetricDifference => expected != inside,
                };
            }
            let pair = [i64::from(now.count_ones()), i64::from(expected)];
            assert_eq!(tree.score(), pair);
            assert_eq!(tree.last_write(), writer);
            assert_eq!(audit.decision()?, (pair, writer));
            last = now;
        }
    }
    ledger.seal()
}

pub(in crate::algebraic::general) fn check_faults<'l>(
    g: &mut super::Geometry<'_, '_>, f: &super::Fragments<'_>, a: &super::Arrangement<'_>,
    ledger: &'l ResourceLedger,
) -> Result<()> {
    use super::{Incidence, verify};
    use cosmos_foundation::ErrorCode;
    let ops = [Operation::Union, Operation::Difference, Operation::Intersection];
    let roles = [0, 1, 0];
    let ends = [4, 8];
    let table = Incidence::build(f, a, &ends, &roles, ledger, EMPTY)?;
    table.verify(f, a, &ends, &roles, EMPTY)?;
    for (bad_ends, bad_roles) in [(ends, [0, 0, 1]), ([3, 8], roles)] {
        let err = table.verify(f, a, &bad_ends, &bad_roles, EMPTY).unwrap_err();
        assert_eq!(err.code, ErrorCode::CandidateRejected);
    }
    let (mut c, writes) = super::build(g, f, a, ledger, &ops, &roles, &ends, true)?;
    let mut writes = writes.unwrap();
    let data = writes.0.as_mut_slice();
    let last = data[0];
    data[0] = if last == 0 { super::NONE } else { 0 };
    let wrong = verify::check(g, f, a, &c, &table, &ops, ledger, Some(data)).unwrap_err();
    assert_eq!(wrong.code, ErrorCode::CandidateRejected);
    data[0] = last;
    c.windings.as_mut_slice()[0][1] ^= 1;
    let error = verify::check(g, f, a, &c, &table, &ops, ledger, Some(data)).unwrap_err();
    assert_eq!(error.code, ErrorCode::CandidateRejected);
    Ok(())
}
