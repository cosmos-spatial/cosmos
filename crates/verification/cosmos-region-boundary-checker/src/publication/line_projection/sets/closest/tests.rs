use super::{
    audit, entry::{control, execute}, rank::Rank,
    super::{borrowed, super::{
        PublishedLineProjection as Projection, project_published_region, result::Output, scalar::Numbers,
        tests::{AXIS, CANCEL, area, clean, rectangle},
    }},
};
use crate::region_boolean::WORKING_SET_LIMIT;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_runtime::ResourceLedger;

fn pieces(spans: &[[i32; 2]]) -> Projection {
    let contours: Vec<_> = spans.iter().map(|&[a, b]| rectangle([a, 0, b, 1])).collect();
    let refs: Vec<_> = contours.iter().map(|r| r.as_slice()).collect();
    project_published_region(&area(&refs), AXIS, CANCEL, 0).unwrap().0
}

fn ledger(input: [&Projection; 2], cancel: CancellationToken<'_>, limit: u64) -> ResourceLedger {
    ResourceLedger::new(borrowed(input, cancel).unwrap(), control().unwrap(), limit, WORKING_SET_LIMIT).unwrap()
}

#[test]
fn later_ties_longer_bridges_wrong_contact_and_omission_are_rejected() {
    let a = pieces(&[[1, 4], [12, 15]]);
    let b = pieces(&[[7, 9], [27, 31]]);
    // [4,7] 与 [9,12] 并列，参数更小的前者胜出。
    let correct = a.closest_span(&b).unwrap();
    let none = a.intersect(&b).unwrap();
    let wrong_contact = a.closest_span(&a).unwrap();
    let inputs = [&a, &b];
    let book = ledger(inputs, CANCEL, WORKING_SET_LIMIT);
    {
        let mut numbers = Numbers::new(32, &book, CANCEL).unwrap();
        let mut rank = Rank::new(32, &book, CANCEL).unwrap();
        let mut check = |value: &Projection| {
            let data = Output { words: value.words.as_slice(), count: value.interval_count() };
            audit::verify(inputs, &data, &mut rank, &mut numbers)
        };
        check(&correct).unwrap();
        for forged in [pieces(&[[9, 12]]), pieces(&[[15, 27]]), wrong_contact, none] {
            assert_eq!(check(&forged).unwrap_err().code, ErrorCode::CandidateRejected);
        }
    }
    book.seal().unwrap();
    let contact = pieces(&[[3, 5], [13, 14]]);
    let later = pieces(&[[13, 14]]).closest_span(&contact).unwrap();
    let book = ledger([&a, &contact], CANCEL, WORKING_SET_LIMIT);
    {
        let mut numbers = Numbers::new(32, &book, CANCEL).unwrap();
        let mut rank = Rank::new(32, &book, CANCEL).unwrap();
        let forged = Output { words: later.words.as_slice(), count: later.interval_count() };
        let err = audit::verify([&a, &contact], &forged, &mut rank, &mut numbers).unwrap_err();
        assert_eq!(err.code, ErrorCode::CandidateRejected);
    }
    book.seal().unwrap();
}

#[test]
fn mutations_of_the_frozen_record_do_not_reach_commit() {
    let a = pieces(&[[1, 4]]);
    let b = pieces(&[[8, 9]]);
    for index in [0, 1, 2] {
        let book = ledger([&a, &b], CANCEL, WORKING_SET_LIMIT);
        let err = execute([&a, &b], &book, CANCEL, |words| {
            let start = words[1] as usize;
            let frame = words[0] as usize;
            match index {
                0 => { assert_eq!(words[start], 0); words[start] = 1; }
                1 => { assert_eq!(words[start + 11], 8); words[start + 11] = 9; }
                _ => { assert_eq!(words[frame + 11], 1); words[frame + 11] = 2; }
            }
        }, || panic!("不得交付")).err().unwrap();
        assert_eq!(err.code, ErrorCode::CandidateRejected);
        clean(&book);
    }
}

#[test]
fn accounting_same_owner_a_byte_short_and_late_cancellation() {
    let a = pieces(&[[1, 3], [8, 11]]);
    let b = pieces(&[[7, 8], [15, 18]]);
    let (_, same) = a.closest_span_with_cost(&a, CANCEL).unwrap();
    assert_eq!(same.borrowed_bytes, a.allocation_bytes() + core::mem::size_of_val(&a) as u64);
    let state = CancellationState::new();
    let token = state.token();
    let (_, pair) = a.closest_span_with_cost(&b, token).unwrap();
    assert_eq!(pair.borrowed_bytes, a.allocation_bytes() + b.allocation_bytes()
        + 2 * core::mem::size_of_val(&a) as u64 + token.borrowed_state_bytes() as u64);
    let peak = pair.peak_controlled_bytes;
    println!("最短连接段内测峰值 {peak}");
    let low = ledger([&a, &b], token, peak - 1);
    let err = execute([&a, &b], &low, token, |_| {}, || panic!("不得交付")).err().unwrap();
    assert_eq!(err.code, ErrorCode::BudgetExceeded);
    clean(&low);
    for stage in [ErrorStage::CandidateValidation, ErrorStage::Commit] {
        let state = CancellationState::new();
        let current = ledger([&a, &b], state.token(), peak);
        let err = execute([&a, &b], &current, state.token(),
            |_| { if stage == ErrorStage::CandidateValidation { state.request_cancel(); } },
            || { if stage == ErrorStage::Commit { state.request_cancel(); } },
        ).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(stage)));
        clean(&current);
    }
}
