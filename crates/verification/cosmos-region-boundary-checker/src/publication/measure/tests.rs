use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_pointset::{Point, RawPoint32};
use cosmos_runtime::{LedgerState, ResourceLedger};

use super::{
    entry::{borrowed, control, execute}, evaluate::evaluate, result, source::Source,
};
use crate::{Disk, publication::publish_disk_union};

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

fn disk(x: i32, y: i32, diameter_nm: u32) -> Disk {
    Disk { center: Point::try_from_i32(RawPoint32::new(x, y)).unwrap(), diameter_nm }
}

fn ledger(source: Source<'_>, remaining: u64) -> ResourceLedger {
    let b = borrowed(source).unwrap();
    let e = control(0).unwrap();
    let limit = b + e + remaining;
    ResourceLedger::new(b, e, limit, limit).unwrap()
}

fn sealed(ledger: &ResourceLedger) {
    let snapshot = ledger.snapshot();
    assert_eq!(snapshot.state, LedgerState::Sealed);
    assert_eq!(snapshot.pending, 0);
    assert_eq!(snapshot.used, snapshot.exit);
}

#[test]
fn measure_checker_rejects_actual_wrong_precision_unit_and_endpoint_amplitudes() {
    let region = publish_disk_union(&[disk(0, 0, 10)], CANCEL, 0).unwrap();
    let source = Source::Region(&region);
    let mutations: [fn(&mut [u32]); 4] = [
        |words| words[1] += 1,
        |words| words[2] += 1,
        |words| words[4] = 1,
        |words| *words.last_mut().unwrap() ^= 1,
    ];
    for change in mutations {
        let ledger = ledger(source, 128 * 1024);
        let error = execute(source, 24, &ledger, CANCEL, true, change, || {}).err().unwrap();
        assert_eq!(error.code, ErrorCode::CandidateRejected);
        sealed(&ledger);
    }

    let source_2 = publish_disk_union(&[disk(0, 0, 10)], CANCEL, 0).unwrap();
    let ledger = ledger(source, 128 * 1024);
    let context = cosmos_numeric::dyadic::DyadicContext::new(88, &ledger, CANCEL);
    let cert = evaluate(source, 24, &context, true, CANCEL).unwrap();
    let mut actual = vec![0u32; result::encode(&cert, None, CANCEL).unwrap()];
    result::encode(&cert, Some(&mut actual), CANCEL).unwrap();
    let error = result::check(&actual, Source::Region(&source_2), 24, &cert, &context, CANCEL).unwrap_err();
    assert_eq!(error.code, ErrorCode::CandidateRejected);
}

#[test]
fn measure_checker_wide_budget_and_both_late_cancel_paths_return_all_charges() {
    let region = publish_disk_union(&[disk(0, 0, 10)], CANCEL, 0).unwrap();
    let source = Source::Region(&region);
    let first = ledger(source, 131_072);
    let (_, cost) = execute(source, 384, &first, CANCEL, true, |_| {}, || {}).unwrap();
    assert_eq!(first.snapshot().state, LedgerState::ClosedWithResult);
    let dynamic = cost.peak_controlled_bytes - first.snapshot().exit - cost.borrowed_bytes;
    assert!(dynamic > cost.result_allocation_bytes);
    let exact = ledger(source, dynamic);
    execute(source, 384, &exact, CANCEL, true, |_| {}, || {}).unwrap();
    let one_short = ledger(source, dynamic - 1);
    let error = execute(source, 384, &one_short, CANCEL, true, |_| {}, || {}).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    sealed(&one_short);

    for stage in [ErrorStage::CandidateValidation, ErrorStage::Commit] {
        let state = CancellationState::new();
        let current = ledger(source, dynamic);
        let error = execute(source, 384, &current, state.token(), true,
            |_| { if stage == ErrorStage::CandidateValidation { state.request_cancel(); } },
            || { if stage == ErrorStage::Commit { state.request_cancel(); } },
        ).err().unwrap();
        assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(stage)));
        sealed(&current);
    }
}
