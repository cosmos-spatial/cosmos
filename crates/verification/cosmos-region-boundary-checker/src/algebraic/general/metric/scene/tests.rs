use super::*;
use crate::{DirectedFragment, PublishedRegion, publish_integer_contours};
use crate::algebraic::general::offset_published_region;
use cosmos_foundation::CancellationState;
use cosmos_runtime::LedgerState;

const NONE: CancellationToken<'static> = CancellationToken::empty();

fn rect(a: i32, b: i32) -> PublishedRegion {
    let p = [[a,0], [b,0], [b,8], [a,8]];
    let edges: [_; 4] = core::array::from_fn(|i| DirectedFragment::Segment { start: p[i], end: p[(i+1)%4] });
    publish_integer_contours(&[&edges], None, NONE, 0).unwrap()
}

#[test]
fn alias_physical_union_budget_and_commit_cancellation_are_atomic() {
    let a = rect(0, 3);
    let b = offset_published_region(&a, 2, NONE).unwrap();
    let items = [(7, Input::Legacy(&a)), (8, Input::Algebraic(&b)), (9, Input::Legacy(&a))];
    let rules = [SceneRule { pair: Some([1, 0]), requirement: SceneRequirement::Covers(3) }];
    let state = CancellationState::new();
    let token = state.token();
    let iter = items.iter().copied();
    let bytes = size_of_val(&items) as u64;
    let build = |n| account(iter.clone(), &rules, bytes, 0, n, token).unwrap();
    let distinct = account(items[..2].iter().copied(), &rules, bytes, 0, WORKING_SET_LIMIT, token).unwrap();
    let full = build(WORKING_SET_LIMIT);
    assert_eq!(full.snapshot().borrowed, distinct.snapshot().borrowed);
    distinct.seal().unwrap();
    let report = execute(iter.clone(), &rules, 0, &full, token, || {}).unwrap();
    assert_eq!(report.conflict_count(), 1);
    let done = full.snapshot();
    assert_eq!(done.state, LedgerState::ClosedWithResult);
    assert_eq!(done.used - done.exit, report.allocation_bytes());
    let peak = done.high_water;
    let low = build(peak - 1);
    let err = execute(iter.clone(), &rules, 0, &low, token, || panic!("不足时不应提交")).err().unwrap();
    assert_eq!(err.code, ErrorCode::BudgetExceeded);
    let exact = build(peak);
    assert_eq!(execute(iter.clone(), &rules, 0, &exact, token, || {}).unwrap().pair_count(), 3);
    let stop = build(peak);
    let err = execute(iter, &rules, 0, &stop, token, || state.request_cancel()).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    for ledger in [&low, &stop] {
        let s = ledger.snapshot();
        assert_eq!((s.state, s.used, s.pending), (LedgerState::Sealed, s.exit, 0));
    }
    std::println!("静态场景混合输入受控峰值 {peak} 字节");
}

#[test]
fn changing_a_business_id_incidence_direction_or_witness_cannot_survive_freeze() -> Result<()> {
    let a = rect(0,3);
    let b = rect(4,6);
    let items = [(15, Input::Legacy(&a)), (13, Input::Legacy(&b))];
    let rules = [SceneRule { pair: Some([1,0]), requirement: SceneRequirement::Covers(1) }];
    let ledger = account(items.iter().copied(), &rules, size_of_val(&items) as u64, 0, WORKING_SET_LIMIT, NONE)?;
    {
        let plan = plan::build(&items, &rules, 1, &ledger, NONE)?;
        let table = evaluate::evaluate(&items, &rules, 1, &plan, &ledger, NONE)?;
        let image = publish::freeze(&items, &rules, 1, plan.candidates, &table, &ledger, NONE)?;
        let words = image.as_slice();
        let check = |w: &[u32]| publish::bind(image::Image::read(w)?, &items, &rules, 1, plan.candidates, &table, NONE);
        check(words)?;
        let rule = image::HEADER + 4;
        let incident = rule + image::RULE + 3;
        let row = incident + 2;
        for i in [image::HEADER, incident, row + 2, row + image::PAIR, words.len()-1] {
            let mut changed = words.to_vec();
            changed[i] ^= 1;
            assert_eq!(check(&changed).unwrap_err().code, ErrorCode::CandidateRejected);
        }
        let mut swapped = words.to_vec();
        swapped.swap(rule, rule + 1);
        assert_eq!(check(&swapped).unwrap_err().code, ErrorCode::CandidateRejected);
    }
    ledger.seal()
}
