use super::*;
use super::super::tests::sample;
use crate::published_region_connectivity;
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_runtime::LedgerState;

const EMPTY: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn wrong_component_endpoint_piece_and_count_do_not_publish() -> Result<()> {
    let (w, r) = sample();
    let index = published_region_connectivity(Input::Legacy(&r), EMPTY, 0)?;
    let ledger = budget(&w, &index, EMPTY, 0, WORKING_SET_LIMIT)?;
    {
        let mut g = Geometry::new(&ledger, EMPTY)?;
        let m = encode::arrange_indexed(&mut g, &w, &index, &ledger)?;
        let mut words = encode::draft(&m, &index, 6, &ledger, EMPTY)?;
        let check = |data: &[u32]| verify::check(&m, &index, 6, data, &ledger, EMPTY);
        let raw = words.as_mut_slice();
        check(raw)?;
        assert!(raw.len() > 24);
        for i in 0..raw.len() {
            raw[i] ^= 1;
            assert_eq!(check(raw).unwrap_err().code, ErrorCode::CandidateRejected);
            raw[i] ^= 1;
        }
        assert_eq!(check(&raw[..raw.len()-1]).unwrap_err().code, ErrorCode::CandidateRejected);
    }
    ledger.seal()?;
    Ok(())
}

#[test]
fn index_curves_and_two_tables_share_the_last_budget_and_cancellation() -> Result<()> {
    let (w, r) = sample();
    let index = published_region_connectivity(Input::Legacy(&r), EMPTY, 0)?;
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(&w, &index, token, 0, WORKING_SET_LIMIT)?;
    let map = execute(&w, &index, token, &full, || {})?;
    assert_eq!(map.len(), 6);
    assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
    let borrowed = w.borrowed_bytes()? + r.borrowed_bytes()? + token.borrowed_state_bytes() as u64;
    assert!(index.index_bytes()? > size_of::<Index<'_>>() as u64);
    assert_eq!(full.snapshot().borrowed, borrowed + index.index_bytes()?);
    let peak = full.snapshot().high_water;
    let low = budget(&w, &index, token, 0, peak-1)?;
    let error = execute(&w, &index, token, &low, || panic!("不得提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    let stop = budget(&w, &index, token, 0, peak)?;
    let error = execute(&w, &index, token, &stop, || state.request_cancel()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    for snapshot in [low.snapshot(), stop.snapshot()] {
        assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, snapshot.exit, 0));
    }
    std::println!("分量线集三份结果受控峰值 {peak} 字节");
    Ok(())
}
