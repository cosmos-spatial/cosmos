use super::{
    super::{
        PublishedLineProjection as Projection, project_published_region, result::Output, scalar::Numbers,
        tests::{AXIS, CANCEL, area, clean, rectangle},
    },
    check, entry::{borrowed, control, execute}, operation::Operation::{Intersection, Union},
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
fn no_signature_for_a_wrong_point_marker_endpoint_or_frame() {
    let a = pieces(&[[1, 3], [8, 11]]);
    let b = pieces(&[[3, 5], [9, 12]]);
    for corrupt in 0..3 {
        let attempt = ledger([&a, &b], CANCEL, WORKING_SET_LIMIT);
        let result = execute([&a, &b], Intersection, &attempt, CANCEL, |words| {
            let frame = words[0] as usize;
            let single = words[1] as usize;
            let span = words[2] as usize;
            match corrupt {
                0 => { assert_eq!(words[single], 1); words[single] = 0; }
                1 => { assert_eq!(words[span + 11], 11); words[span + 11] = 10; }
                _ => { assert_eq!(words[frame + 11], 1); words[frame + 11] = 2; }
            }
        }, || panic!("错误的交集不应进入提交"));
        assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
        clean(&attempt);
    }
}

#[test]
fn an_independently_valid_output_may_still_skip_a_contact_or_bridge_a_gap() {
    let a = pieces(&[[1, 3], [8, 11]]);
    let b = pieces(&[[3, 5], [9, 12]]);
    let attempt = ledger([&a, &b], CANCEL, WORKING_SET_LIMIT);
    {
        let mut numbers = Numbers::new(32, &attempt, CANCEL).unwrap();
        for (op, fake) in [(Intersection, pieces(&[[9, 11]])), (Union, pieces(&[[1, 12]]))] {
            let wrong = Output { words: fake.words.as_slice(), count: fake.count };
            let err = check::output([&a, &b], op, &wrong, &mut numbers).unwrap_err();
            assert_eq!(err.code, ErrorCode::CandidateRejected);
        }
    }
    attempt.seal().unwrap();
    clean(&attempt);
}

#[test]
fn alias_is_counted_once_and_failed_transfers_close_the_budget() {
    let a = pieces(&[[1, 3], [8, 11]]);
    let pair = [&a, &a];
    let state = CancellationState::new();
    let token = state.token();
    let (projection, cost) = a.unite_with_cost(&a, token).unwrap();
    assert_eq!(projection.interval_count(), 2);
    assert_eq!(cost.borrowed_bytes,
        a.allocation_bytes() + core::mem::size_of::<Projection>() as u64 + token.borrowed_state_bytes() as u64);
    let peak = cost.peak_controlled_bytes;
    println!("同帧投影并集样本峰值 {peak}");
    let tight = ledger(pair, token, peak - 1);
    let error = execute(pair, Union, &tight, token, |_| {}, || {}).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    clean(&tight);
    let exact = ledger(pair, token, peak);
    let result = execute(pair, Union, &exact, token, |_| {}, || { state.request_cancel(); });
    let error = result.err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    clean(&exact);
}
