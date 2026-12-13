use super::*;
use crate::{DirectedFragment, PublishedRegion, publish_integer_contours};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_runtime::LedgerState;

const EMPTY: CancellationToken<'static> = CancellationToken::empty();

fn rect([x, y]: [i32; 2], [u, v]: [i32; 2]) -> [DirectedFragment; 4] {
    let corners = [[x, y], [u, y], [u, v], [x, v]];
    core::array::from_fn(|i| DirectedFragment::Segment { start: corners[i], end: corners[(i+1)%4] })
}

fn sample() -> Result<(PublishedRegion, PublishedRegion)> {
    let a = publish_integer_contours(&[&rect([0, 0], [20, 6])], None, EMPTY, 0)?;
    let b = publish_integer_contours(&[&rect([2, 6], [6, 8]), &rect([9, 3], [15, 8])], None, EMPTY, 0)?;
    Ok((a, b))
}

#[test]
fn wrong_crossing_or_common_edge_membership_is_rejected() -> Result<()> {
    let (a, b) = sample()?;
    let inputs = [Input::Legacy(&a), Input::Legacy(&b)];
    let ledger = budget(Pair::Regions(inputs), EMPTY, 0, WORKING_SET_LIMIT)?;
    {
        let mut g = Geometry::new(&ledger, EMPTY)?;
        let (f, split) = source::stage(&mut g, inputs, &ledger)?;
        source::verify(&mut g, &f, split, inputs)?;
        let a = Arrangement::construct_published(&mut g, &f, split, &ledger)?;
        let deltas = check::embedding_pair(&mut g, &f, &a, split, &ledger)?;
        let mut result = select(&a, deltas.as_slice(), &ledger, EMPTY)?;
        let check = |r: &Selected<'_>| verify::check(&a, split, r, &ledger, EMPTY);
        check(&result)?;
        assert_eq!(result.curves.as_slice().iter().filter(|&&keep| keep).count(), 1);
        assert_eq!(result.points.as_slice().iter().filter(|&&keep| keep).count(), 2);
        let shared = result.curves.as_slice().iter().position(|&b| b).unwrap();
        let crossing = result.points.as_slice().iter().position(|&b| b).unwrap();
        let covered = a.atoms.as_slice()[shared].ends[0];
        result.points.as_mut_slice().swap(crossing, covered);
        assert_eq!(check(&result).unwrap_err().code, ErrorCode::CandidateRejected);
        result.points.as_mut_slice().swap(crossing, covered);
        let single = result.curves.as_slice().iter().position(|&b| !b).unwrap();
        result.curves.as_mut_slice().swap(single, shared);
        assert_eq!(check(&result).unwrap_err().code, ErrorCode::CandidateRejected);
        result.curves.as_mut_slice().swap(single, shared);
        for i in 0..a.atoms.len() {
            result.curves.as_mut_slice()[i] ^= true;
            assert_eq!(check(&result).unwrap_err().code, ErrorCode::CandidateRejected);
            result.curves.as_mut_slice()[i] ^= true;
        }
        for v in 0..a.vertices.len() {
            result.points.as_mut_slice()[v] ^= true;
            assert_eq!(check(&result).unwrap_err().code, ErrorCode::CandidateRejected);
            result.points.as_mut_slice()[v] ^= true;
        }
    }
    ledger.seal()?;
    Ok(())
}

#[test]
fn alias_and_joint_delivery_with_the_last_cancellation() -> Result<()> {
    let (a, b) = sample()?;
    let state = CancellationState::new();
    let token = state.token();
    let alias = Pair::Regions([Input::Legacy(&a); 2]);
    let same = budget(alias, token, 0, WORKING_SET_LIMIT)?;
    let actual = execute(alias, token, &same, || {})?;
    assert_eq!((actual.curves.len(), actual.points.len()), (4, 0));
    let borrowed = a.borrowed_bytes()? + token.borrowed_state_bytes() as u64;
    assert_eq!(same.snapshot().borrowed, borrowed);
    let mixed = Pair::Regions([Input::Legacy(&a), Input::Legacy(&b)]);
    let full = budget(mixed, token, 0, WORKING_SET_LIMIT)?;
    let parts = execute(mixed, token, &full, || {})?;
    assert_eq!((parts.area.piece_count(), parts.curves.len(), parts.points.len()), (0, 1, 2));
    assert_eq!(full.snapshot().borrowed, borrowed + b.borrowed_bytes()?);
    assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
    let peak = full.snapshot().high_water;
    let low = budget(mixed, token, 0, peak-1)?;
    let error = execute(mixed, token, &low, || panic!("不得提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    let stop = budget(mixed, token, 0, peak)?;
    let error = execute(mixed, token, &stop, || state.request_cancel()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    for snap in [low.snapshot(), stop.snapshot()] {
        assert_eq!((snap.state, snap.used, snap.pending), (LedgerState::Sealed, snap.exit, 0));
    }
    std::println!("真边界完整交峰值 {peak} 字节");
    Ok(())
}
