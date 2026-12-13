use super::*;
use crate::published_region_connectivity;
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::ContourClosure;
use cosmos_runtime::LedgerState;
use cosmos_support_checker::{DirectedContour, DirectedFragment as Edge, publish_integer_support};

const EMPTY: CancellationToken<'static> = CancellationToken::empty();

fn wire() -> PublishedSupport {
    let edges = [[0, 12, 3], [9, 3, 3], [7, 0, 0]].map(|[a, b, y]| Edge::Segment {
        start: [a, y], end: [b, y],
    });
    let contours = edges.each_ref().map(|e| DirectedContour {
        fragments: core::slice::from_ref(e), closure: ContourClosure::Open,
    });
    publish_integer_support(&contours, EMPTY, 0).unwrap()
}

#[test]
fn directory_and_interval_block_replacement_are_rejected() -> Result<()> {
    let (_, r) = super::super::super::tests::sample();
    let w = wire();
    let input = Input::Legacy(&r);
    let index = published_region_connectivity(input, EMPTY, 0)?;
    let ledger = budget(&w, &index, EMPTY, 0, WORKING_SET_LIMIT)?;
    {
        let mut words = intervals::draft(&w, &ledger, EMPTY)?;
        let raw = words.as_mut_slice();
        assert_eq!(raw.len(), 7);
        let check = |data: &[u32]| intervals::check(&w, data, EMPTY).map(|d| d.len());
        assert_eq!(check(&raw[..])?, 4);
        for i in 0..raw.len() {
            raw[i] ^= 1;
            assert_eq!(check(&raw[..]).unwrap_err().code, ErrorCode::CandidateRejected);
            raw[i] ^= 1;
        }
        let directory = intervals::check(&w, raw, EMPTY)?;
        let mut g = Geometry::new(&ledger, EMPTY)?;
        let (mut f, split) = intervals::stage(&mut g, input, &w, directory, &ledger)?;
        let check = |g: &mut Geometry<'_, '_>, f: &_| intervals::verify(g, f, split, input, &w, 4);
        check(&mut g, &f)?;
        let first = directory.range(0).unwrap();
        let start = if first.len() == 3 { split } else { split + 1 };
        // 同载体上的相邻直段端点替换，载体、方向和数量都仍合法。
        let replacement = f.pieces.as_slice()[start + 1].endpoints;
        f.pieces.as_mut_slice()[start].endpoints = replacement;
        assert_eq!(check(&mut g, &f).unwrap_err().code, ErrorCode::CandidateRejected);
    }
    ledger.seal()?;
    Ok(())
}

#[test]
fn interval_directory_is_returned_in_the_same_commit_as_the_three_existing_tables() -> Result<()> {
    let (_, r) = super::super::super::tests::sample();
    let w = wire();
    let index = published_region_connectivity(Input::Legacy(&r), EMPTY, 0)?;
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(&w, &index, token, 0, WORKING_SET_LIMIT)?;
    let map = execute(&w, &index, token, &full, || {})?;
    assert_eq!(map.len(), 5);
    assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
    let borrowed = w.borrowed_bytes()? + r.borrowed_bytes()? + token.borrowed_state_bytes() as u64;
    assert_eq!(full.snapshot().borrowed, borrowed + index.index_bytes()?);
    let peak = full.snapshot().high_water;
    let low = budget(&w, &index, token, 0, peak-1)?;
    let error = execute(&w, &index, token, &low, || panic!("不得提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    let stop = budget(&w, &index, token, 0, peak)?;
    let error = execute(&w, &index, token, &stop, || state.request_cancel()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    for snap in [low.snapshot(), stop.snapshot()] {
        assert_eq!((snap.state, snap.used, snap.pending), (LedgerState::Sealed, snap.exit, 0));
    }
    std::println!("有向来源分段四份结果受控峰值 {peak} 字节");
    Ok(())
}
