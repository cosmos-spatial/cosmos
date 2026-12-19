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
    let cert = evaluate(source, 24, &context, &ledger, true, CANCEL).unwrap().unwrap();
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

#[test]
fn ordinary_contact_identity_actual_borrowing_and_late_exits() -> cosmos_foundation::Result<()> {
    use crate::{DirectedFragment, contact_curves_published_regions, publish_integer_contours};
    use super::entry::budget;

    let rect = |x| {
        let p = [[x, 0], [x+5, 0], [x+5, 6], [x, 6]];
        let edges = core::array::from_fn::<_, 4, _>(|i| DirectedFragment::Segment {
            start: p[i], end: p[(i+1)%4],
        });
        publish_integer_contours(&[&edges], None, CANCEL, 0)
    };
    let (a, b) = (rect(0)?, rect(5)?);
    let first = contact_curves_published_regions(&a, &b, CANCEL)?;
    let other = contact_curves_published_regions(&a, &b, CANCEL)?;
    drop((a, b));
    let source = Source::Contacts(&first);
    let state = CancellationState::new();
    let token = state.token();
    let make = |limit| budget(source, 0, token, limit);
    let full = make(crate::region_boolean::WORKING_SET_LIMIT)?;
    let (words, cost) = execute(source, 256, &full, token, true, |_| {}, || {})?;
    assert_eq!(cost.borrowed_bytes, first.allocation_bytes() + core::mem::size_of_val(&first) as u64
        + token.borrowed_state_bytes() as u64);
    assert_eq!(cost.edge_count, 1);
    assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
    assert_eq!(cost.result_allocation_bytes, words.allocation_bytes());
    let peak = cost.peak_controlled_bytes;
    drop(words);
    let test = make(crate::region_boolean::WORKING_SET_LIMIT)?;
    {
        let ctx = cosmos_numeric::dyadic::DyadicContext::new(96, &test, token);
        let cert = evaluate(source, 32, &ctx, &test, true, token)?.unwrap();
        assert!(cert.area.is_none());
        let mut words = vec![0u32; result::encode(&cert, None, token)?];
        result::encode(&cert, Some(&mut words), token)?;
        result::check(&words, source, 32, &cert, &ctx, token)?;
        let err = result::check(&words, Source::Contacts(&other), 32, &cert, &ctx, token).unwrap_err();
        assert_eq!(err.code, ErrorCode::CandidateRejected);
    }
    test.seal()?;
    let low = make(peak - 1)?;
    let err = execute(source, 256, &low, token, true, |_| {}, || panic!("不得签发")).err().unwrap();
    assert_eq!(err.code, ErrorCode::BudgetExceeded);
    sealed(&low);
    let commit = make(peak)?;
    let err = execute(source, 256, &commit, token, true, |_| {}, || { state.request_cancel(); }).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    sealed(&commit);
    std::println!("普通接触曲段度量峰值 {peak} 字节");
    Ok(())
}
