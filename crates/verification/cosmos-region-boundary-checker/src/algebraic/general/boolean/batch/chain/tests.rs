use super::*;
use crate::{DirectedFragment, PublishedRegion, publish_integer_contours};
use crate::algebraic::general::offset_published_region;
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_runtime::LedgerState;

const EMPTY: CancellationToken<'static> = CancellationToken::empty();

fn rect(x: i32, u: i32) -> Result<PublishedRegion> {
    let p = [[x, 0], [u, 0], [u, 5], [x, 5]];
    let edges = core::array::from_fn::<_, 4, _>(|i| DirectedFragment::Segment {
        start: p[i], end: p[(i + 1) % 4],
    });
    publish_integer_contours(&[&edges], None, EMPTY, 0)
}

#[test]
fn repeated_seed_offset_shares_storage_and_failed_exit_refunds_everything() -> Result<()> {
    use Operation::*;
    let seed = rect(0, 8)?;
    let expanded = offset_published_region(&seed, 2, EMPTY)?;
    let cut = rect(3, 4)?;
    let list = [
        (Union, Input::Legacy(&seed)), (Union, Input::Algebraic(&expanded)),
        (Difference, Input::Legacy(&cut)), (SymmetricDifference, Input::Legacy(&seed)),
        (Intersection, Input::Algebraic(&expanded)),
    ];
    let state = CancellationState::new();
    let token = state.token();
    let bytes = core::mem::size_of_val(&list) as u64;
    let items = list.iter().copied();
    let account = |limit| admit(items.clone(), token, bytes, 0, limit);
    let ledger = account(WORKING_SET_LIMIT)?;
    let borrowed = seed.borrowed_bytes()? + cut.borrowed_bytes()? + expanded.boundary_borrowed_bytes()?
        + bytes + token.borrowed_state_bytes() as u64;
    assert_eq!(ledger.snapshot().borrowed, borrowed);
    let result = execute(items.clone(), token, &ledger, || {})?;
    assert!(result.piece_count() > 0);
    let peak = ledger.snapshot().high_water;
    assert_eq!(ledger.snapshot().state, LedgerState::ClosedWithResult);
    drop(result);
    let low = account(peak - 1)?;
    let e = execute(items.clone(), token, &low, || panic!("不得签发")).err().unwrap();
    assert_eq!(e.code, ErrorCode::BudgetExceeded);
    let stop = account(peak)?;
    let e = execute(items, token, &stop, || state.request_cancel()).err().unwrap();
    assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    for s in [low.snapshot(), stop.snapshot()] {
        assert_eq!((s.state, s.used, s.pending), (LedgerState::Sealed, s.exit, 0));
    }
    std::println!("混合布尔链受控峰值 {peak} 字节");
    Ok(())
}

#[test]
fn changed_occurrence_binding_and_changed_member_are_rejected() -> Result<()> {
    let (left, right) = (rect(0, 5)?, rect(5, 10)?);
    let list = [(Operation::Union, Input::Legacy(&left)), (Operation::Difference, Input::Legacy(&right))];
    let ledger = admit(list.into_iter(), EMPTY, core::mem::size_of_val(&list) as u64, 0, WORKING_SET_LIMIT)?;
    {
        let mut g = Geometry::new(&ledger, EMPTY)?;
        let (f, _) = super::super::source::stage(&mut g, list.map(|(_, v)| v), &ledger)?;
        let a = Arrangement::construct(&mut g, &f, &ledger)?;
        check::embedding(&mut g, &f, &a, &ledger)?;
        ordered::tests::check_faults(&mut g, &f, &a, &ledger)?;
    }
    ledger.seal()
}
