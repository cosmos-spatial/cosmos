use super::*;
use crate::{DirectedFragment, publish_integer_contours};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::ContourClosure;
use cosmos_runtime::LedgerState;
use cosmos_support_checker::{DirectedContour, DirectedFragment as Edge, publish_integer_support};

const EMPTY: CancellationToken<'static> = CancellationToken::empty();

pub(super) fn sample() -> (PublishedSupport, crate::PublishedRegion) {
    let v = [[0, 0], [8, 0], [8, 6], [0, 6]];
    let rect = [0, 1, 2, 3].map(|i| DirectedFragment::Segment { start: v[i], end: v[(i+1)%4] });
    let r = publish_integer_contours(&[&rect], None, EMPTY, 0).unwrap();
    let edges = [0, 3].map(|y| Edge::Segment { start: [-2, y], end: [10, y] });
    let rows = edges.each_ref().map(|e| DirectedContour {
        fragments: core::slice::from_ref(e), closure: ContourClosure::Open,
    });
    (publish_integer_support(&rows, EMPTY, 0).unwrap(), r)
}

#[test]
fn directory_geometry_order_and_all_classes_are_bound_to_the_real_wire() -> Result<()> {
    let (wire, r) = sample();
    let input = Input::Legacy(&r);
    let ledger = budget(&wire, input, EMPTY, 0, WORKING_SET_LIMIT)?;
    {
        let mut g = Geometry::new(&ledger, EMPTY)?;
        let m = arrange(&mut g, &wire, input, &ledger)?;
        let (mut selected, mut words) = encode::draft(&m, input.len(), &ledger, EMPTY)?;
        let mut check = |s: &[bool], rows: &[u32]| verify::check(&mut g, &m, input.len(), s, rows, &ledger);
        check(selected.as_slice(), words.as_slice())?;
        let raw = words.as_mut_slice();
        assert_eq!(&raw[..3], &[0, 3, 6]);
        for pos in 0..raw.len() {
            let mask: &[u32] = if pos >= 3 && (pos-3)%4 == 2 { &[1, 4, 16, 64, 128] } else { &[1] };
            for &bits in mask {
                raw[pos] ^= bits;
                assert_eq!(check(selected.as_slice(), raw).unwrap_err().code, ErrorCode::CandidateRejected);
                raw[pos] ^= bits;
            }
        }
        // 首尾两段同为外部，整行交换仍必须因行进方向和接续错误而拒绝。
        for i in 0..4 { raw.swap(3+i, 11+i); }
        assert_eq!(check(selected.as_slice(), raw).unwrap_err().code, ErrorCode::CandidateRejected);
        for i in 0..4 { raw.swap(3+i, 11+i); }
        selected.as_mut_slice()[0] ^= true;
        assert_eq!(check(selected.as_slice(), raw).unwrap_err().code, ErrorCode::CandidateRejected);
    }
    ledger.seal()?;
    Ok(())
}

#[test]
fn metadata_and_curves_share_the_last_cancellation_and_budget() -> Result<()> {
    let (wire, r) = sample();
    let input = Input::Legacy(&r);
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(&wire, input, token, 0, WORKING_SET_LIMIT)?;
    let index = execute(&wire, input, token, &full, || {})?;
    assert_eq!(index.len(), 6);
    assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
    let borrowed = wire.borrowed_bytes()? + r.borrowed_bytes()? + token.borrowed_state_bytes() as u64;
    assert_eq!(full.snapshot().borrowed, borrowed);
    let peak = full.snapshot().high_water;
    let low = budget(&wire, input, token, 0, peak-1)?;
    let error = execute(&wire, input, token, &low, || panic!("不得提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    let stop = budget(&wire, input, token, 0, peak)?;
    let error = execute(&wire, input, token, &stop, || state.request_cancel()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    for snapshot in [low.snapshot(), stop.snapshot()] {
        assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, snapshot.exit, 0));
    }
    std::println!("线集分段两份结果受控峰值 {peak} 字节");
    Ok(())
}
