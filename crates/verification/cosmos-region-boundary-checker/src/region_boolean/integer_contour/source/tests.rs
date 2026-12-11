use super::{IntegerContours, WORKING_SET_LIMIT, control_bytes, measure_integer_contours, run};
use crate::{DirectedFragment, contact_curves_published_regions, publish_integer_contours};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::FillRule::{EvenOdd, NonZero};
use cosmos_runtime::{LedgerState, ResourceLedger};
use core::mem::size_of_val;

const TOKEN: CancellationToken<'_> = CancellationToken::empty();

fn square(x: i32) -> [DirectedFragment; 4] {
    let points = [[x, 0], [x + 4, 0], [x + 4, 4], [x, 4]];
    core::array::from_fn(|i| DirectedFragment::Segment { start: points[i], end: points[(i + 1) % 4] })
}

#[test]
fn overlapping_source_slices_keep_occurrences_and_charge_the_exact_borrow() {
    let row = square(0);
    for input in [
        [&row[0..2], &row[1..], &row[..]],
        [&row[2..], &row[1..], &row[..]],
        [&row[..], &row[0..2], &row[1..]],
    ] {
        let (count, bytes) = measure_integer_contours(IntegerContours::Closed(&input), 0, WORKING_SET_LIMIT, TOKEN).unwrap();
        assert_eq!(count, input.iter().map(|entry| entry.len()).sum());
        assert_eq!(bytes, (size_of_val(&input) + size_of_val(&row)) as u64);
    }
}

#[test]
fn budget_and_commit_cancellation_release_integer_sources_and_windings() {
    let row = square(0);
    let input = [&row[..], &row[..]];
    let rule = Some(NonZero);
    let fixed = control_bytes(rule, 0).unwrap();
    let (count, borrowed) = measure_integer_contours(IntegerContours::Closed(&input), fixed, WORKING_SET_LIMIT, TOKEN).unwrap();
    let success = ResourceLedger::new(borrowed, fixed, u64::MAX, u64::MAX).unwrap();
    let published = run(&input, count, rule, &success, TOKEN, || {}).unwrap();
    let allocation = published.borrowed_bytes().unwrap() - core::mem::size_of_val(&published) as u64;
    let finished = success.snapshot();
    assert_eq!((finished.state, finished.used, finished.pending),
        (LedgerState::ClosedWithResult, fixed + allocation, 0));

    let limit = finished.high_water - 1;
    let tight = ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
    let error = run(&input, count, rule, &tight, TOKEN, || panic!("预算拒绝须先于提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    let cancellation = CancellationState::new();
    let ledger = ResourceLedger::new(borrowed, fixed, u64::MAX, u64::MAX).unwrap();
    let error = run(&input, count, rule, &ledger, cancellation.token(), || {
        let ready = ledger.snapshot();
        assert_eq!((ready.state, ready.used, ready.pending), (LedgerState::Open, fixed + allocation, 0));
        cancellation.request_cancel();
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    for failed in [tight, ledger] {
        let snapshot = failed.snapshot();
        assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, fixed, 0));
    }
}

#[test]
fn contact_curves_use_published_result_boundary_after_fill() {
    let row = square(0);
    let input = [&row[..], &row[..]];
    let filled = publish_integer_contours(&input, Some(NonZero), TOKEN, 0).unwrap();
    let empty = publish_integer_contours(&input, Some(EvenOdd), TOKEN, 0).unwrap();
    let neighbor = publish_integer_contours(&[&square(4)], None, TOKEN, 0).unwrap();
    let curves = contact_curves_published_regions(&filled, &neighbor, TOKEN).unwrap();
    assert_eq!(curves.curve_count(), 1);
    let points = curves.curve(0).unwrap().endpoints;
    for (id, point) in points.into_iter().enumerate() {
        let [x, y] = point.0.map(|v| {
            assert!(v.radical().is_none());
            let center = v.center();
            assert_eq!(center.denominator_limbs(), [1]);
            center.numerator_limbs()
        });
        assert_eq!(x, [4]);
        assert_eq!(y, if id == 0 { &[][..] } else { &[4][..] });
    }
    let curves = contact_curves_published_regions(&empty, &neighbor, TOKEN).unwrap();
    assert_eq!(curves.curve_count(), 0);
}
