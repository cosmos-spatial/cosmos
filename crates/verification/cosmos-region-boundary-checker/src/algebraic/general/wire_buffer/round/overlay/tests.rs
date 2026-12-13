use super::*;
use crate::segment_profile::ClearanceSupport;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_runtime::LedgerState;
use cosmos_support_checker::DirectedFragment;

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn input_count_limit_applies_per_side_after_entry_cancellation() {
    let limit = u32::MAX as usize;
    super::super::validate_sizes([limit,limit], CANCEL).unwrap();
    for lengths in [[limit+1,0], [limit,limit+1]] {
        let e = super::super::validate_sizes(lengths, CANCEL).unwrap_err();
        assert_eq!((e.code,e.stage,e.input_index),
            (ErrorCode::InputSizeExceeded,Some(ErrorStage::InputValidation),None));
    }
    let state = CancellationState::new();
    state.request_cancel();
    let e = super::super::validate_sizes([limit+1,0], state.token()).unwrap_err();
    assert_eq!((e.code,e.stage), (ErrorCode::Cancelled,Some(ErrorStage::InputValidation)));
}

fn pad(x: i32, diameter_nm: u32) -> RoundSupport {
    let p = Point::try_from_i32(RawPoint32::new(x,0)).unwrap();
    RoundSupport { support: ClearanceSupport::Point(p), diameter_nm }
}

fn line(y: i32) -> RoundSupport {
    let s = DirectedFragment::Segment { start: [0,y], end: [8,y] };
    RoundSupport { support: ClearanceSupport::Fragment(s), diameter_nm: 3 }
}

#[test]
fn zero_occurrences_and_multiple_blocks_do_not_shift_the_split() {
    let l = [pad(3,0), line(0), pad(0,0)];
    let r = [pad(1,0), pad(1,3)];
    let inputs = [&l[..], &r[..]];
    let ledger = budget(inputs, CANCEL, 0, WORKING_SET_LIMIT).unwrap();
    let mut g = Geometry::new(&ledger, CANCEL).unwrap();
    let f = bound_blocks(&mut g, inputs, 2, &ledger).unwrap();
    let split = f.blocks.as_slice()[3].range[0];
    assert_eq!(check_split(&f, l.len(), split, CANCEL).unwrap(), [3,1]);
    for wrong in [0, l.len(), split-1, split+1, f.pieces.len()] {
        assert_eq!(check_split(&f, l.len(), wrong, CANCEL).unwrap_err().code, ErrorCode::CandidateRejected);
    }
}

#[test]
fn overlapping_borrow_and_three_results_are_atomic_on_every_exit() {
    // 两批共用中间的圆盘地址。另在直段上共边，在两小盘之间外切。
    let data = [line(0),pad(20,3),pad(32,4),line(3),pad(23,3)];
    let inputs = [&data[..3],&data[2..]];
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(inputs, token, 0, WORKING_SET_LIMIT).unwrap();
    assert_eq!(full.snapshot().borrowed,
        (core::mem::size_of_val(&data) + token.borrowed_state_bytes()) as u64);
    let result = execute(inputs, None, token, &full, || {}).unwrap();
    assert!(result.area.piece_count() > 0);
    assert_eq!((result.curves.len(),result.points.len()),(1,1));
    assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
    let peak = full.snapshot().high_water;
    let low = budget(inputs, token, 0, peak - 1).unwrap();
    let e = execute(inputs, None, token, &low, || panic!("预算不足时不提交")).err().unwrap();
    assert_eq!(e.code, ErrorCode::BudgetExceeded);
    let stop = budget(inputs, token, 0, peak).unwrap();
    let e = execute(inputs, None, token, &stop, || state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water, peak);
    for s in [low.snapshot(),stop.snapshot()] {
        assert_eq!((s.state,s.used,s.pending), (LedgerState::Sealed,s.exit,0));
    }
    std::println!("双批普通交三部分同存受控峰值 {peak} 字节");
}
