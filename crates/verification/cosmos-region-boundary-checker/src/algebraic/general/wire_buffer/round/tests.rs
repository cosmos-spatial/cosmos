use super::*;
use crate::segment_profile::ClearanceSupport;
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_pointset_checker::{Point as InputPoint, RawPoint32};
use cosmos_runtime::LedgerState;
use cosmos_support_checker::DirectedFragment;

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

fn batch() -> [RoundSupport; 3] {
    let p = |x,y| InputPoint::try_from_i32(RawPoint32::new(x,y)).unwrap();
    [
        RoundSupport { support: ClearanceSupport::Point(p(0,0)), diameter_nm: 7 },
        RoundSupport {
            support: ClearanceSupport::Fragment(DirectedFragment::Segment { start: [0,0], end: [8,0] }),
            diameter_nm: 3,
        },
        RoundSupport {
            support: ClearanceSupport::Circle { center: p(10,0), through: p(13,4) }, diameter_nm: 4,
        },
    ]
}

#[test]
fn swapped_widths_reversed_half_or_relabelled_cap_do_not_certify() {
    let input = batch();
    let ledger = budget(&input, CANCEL, 0, WORKING_SET_LIMIT).unwrap();
    let mut g = Geometry::new(&ledger, CANCEL).unwrap();
    let mut data = build::stage(&mut g, [&input, &[]], 3, &ledger).unwrap();
    let reject = |g: &mut Geometry<'_, '_>, candidate: &Batch<'_>| {
        assert_eq!(bind::check(g, [&input, &[]], candidate).unwrap_err().code, ErrorCode::CandidateRejected);
    };
    bind::check(&mut g, [&input, &[]], &data).unwrap();
    data.radii.as_mut_slice().swap(0, 1);
    reject(&mut g, &data);
    data.radii.as_mut_slice().swap(0, 1);
    let half = data.draft.parents.as_slice()[1];
    data.draft.parents.as_mut_slice()[2].edge = half.edge;
    reject(&mut g, &data);
    data.draft.parents.as_mut_slice()[2].edge.endpoints.swap(0, 1);
    bind::check(&mut g, [&input, &[]], &data).unwrap();
    // 两个中心相同的端盘属于不同直径的原件。把所有原号同步改错仍应拒绝。
    let f = &mut data.draft.blocks;
    let [start,end] = f.blocks.as_slice()[0].range;
    f.blocks.as_mut_slice()[0].source = 1;
    for edge in &mut f.pieces.as_mut_slice()[start..end] { edge.source = 1; }
    reject(&mut g, &data);
}

#[test]
fn pending_union_releases_on_cancel_and_one_byte_shortfall() {
    let input = batch();
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(&input, token, 0, WORKING_SET_LIMIT).unwrap();
    assert!(run(&input, token, &full, || {}).unwrap().piece_count() > 0);
    let peak = full.snapshot().high_water;
    assert_eq!(full.snapshot().borrowed, (size_of_val(&input) + size_of::<CancellationState>()) as u64);
    let short = budget(&input, token, 0, peak - 1).unwrap();
    let e = run(&input, token, &short, || panic!("不足时不能提交")).err().unwrap();
    assert_eq!(e.code, ErrorCode::BudgetExceeded);
    let stop = budget(&input, token, 0, peak).unwrap();
    let e = run(&input, token, &stop, || state.request_cancel()).err().unwrap();
    assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    for report in [short.snapshot(), stop.snapshot()] {
        assert_eq!((report.state, report.used, report.pending), (LedgerState::Sealed, report.exit, 0));
    }
    std::println!("异宽并集混合三项受控峰值 {peak} 字节");
}

#[test]
fn invalid_or_zero_input_stays_charged_until_exit() {
    let mut input = batch();
    for item in &mut input { item.diameter_nm = 0; }
    let state = CancellationState::new();
    let ledger = budget(&input, state.token(), 0, WORKING_SET_LIMIT).unwrap();
    let e = run(&input, state.token(), &ledger, || state.request_cancel()).err().unwrap();
    assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    let exact = WORKING_SET_LIMIT - ledger.snapshot().high_water;
    let state = CancellationState::new();
    let e = publish_round_union(&input, state.token(), exact+1).err().unwrap();
    assert_eq!(e.code, ErrorCode::BudgetExceeded);
    assert_eq!(publish_round_union(&input, state.token(), exact).unwrap().piece_count(), 0);
    input[1].support = ClearanceSupport::Fragment(DirectedFragment::Segment { start: [0,0], end: [0,0] });
    let invalid = budget(&input, CANCEL, 0, WORKING_SET_LIMIT).unwrap();
    let e = run(&input, CANCEL, &invalid, || panic!("坏输入不能提交")).err().unwrap();
    assert_eq!((e.code, e.input_index), (ErrorCode::ContractMismatch, Some(1)));
    for report in [ledger.snapshot(), invalid.snapshot()] {
        assert_eq!((report.state, report.used, report.pending), (LedgerState::Sealed, report.exit, 0));
    }
}
