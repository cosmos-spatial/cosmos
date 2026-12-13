use super::*;
use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_pointset_checker::{Point,RawPoint32};
use cosmos_runtime::LedgerState;
use cosmos_support_checker::DirectedFragment;
use crate::segment_profile::ClearanceSupport;

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

fn sample() -> [RoundSupport; 5] {
    let pad = |x| RoundSupport {
        support: ClearanceSupport::Point(Point::try_from_i32(RawPoint32::new(x,0)).unwrap()),
        diameter_nm: 4,
    };
    let line = |y| RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Segment { start: [0,y], end: [8,y] }),
        diameter_nm: 4,
    };
    [line(0),pad(20),pad(32),pad(24),line(4)]
}

#[test]
fn four_results_and_overlapping_sides_share_one_budget_and_last_cancel() {
    let input = sample();
    let pair = [&input[..3],&input[2..]];
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(pair,token,0,WORKING_SET_LIMIT).unwrap();
    let t = execute(pair,token,&full,|| {}).unwrap();
    assert!(t.intersection().area.piece_count() > 0);
    assert_eq!((t.curve(0).unwrap().left,t.point(0).unwrap().right),(&[0][..],&[1][..]));
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    assert_eq!(full.snapshot().borrowed,(core::mem::size_of_val(&input)+token.borrowed_state_bytes()) as u64);
    let peak = full.snapshot().high_water;
    let low = budget(pair,token,0,peak-1).unwrap();
    let err = execute(pair,token,&low,|| panic!("不足时不可提交")).err().unwrap();
    assert_eq!(err.code,ErrorCode::BudgetExceeded);
    let stop = budget(pair,token,0,peak).unwrap();
    let err = execute(pair,token,&stop,|| state.request_cancel()).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water,peak);
    for s in [low.snapshot(),stop.snapshot()] {
        assert_eq!((s.state,s.used,s.pending), (LedgerState::Sealed,s.exit,0));
    }
    std::println!("双批普通交含来源的四份同存峰值 {peak} 字节");
}

#[test]
fn directory_order_and_exact_row_coverage_are_checked_against_real_passages() {
    let data = sample();
    let pair = [&data[..3],&data[2..]];
    let lens = [3,3];
    let ledger = budget(pair,CANCEL,0,WORKING_SET_LIMIT).unwrap();
    let checked = super::super::with_overlay(pair,None,CANCEL,&ledger,|g,f,a,coverage,split| {
        ordinary::collect_with(g,f,a,coverage,split,&ledger, |curves,points| {
            let mut d = encode::draft(a,f,curves,points,3,&ledger,CANCEL)?;
            // 一条曲段后跟一个孤点，分别来源于 (0,2) 与 (1,1)。
            assert_eq!(d.as_slice(), &[1,1,0,1,2,3,4,0,2,1,1]);
            let check = |words: &[u32]| verify::check(a,f,curves,points,lens,split,words,&ledger,CANCEL);
            check(d.as_slice())?;
            for (index,bad) in [(0,0),(1,2),(2,1),(3,0),(6,3),(7,1),(8,0),(9,2),(10,2)] {
                let original = d.as_slice()[index];
                d.as_mut_slice()[index] = bad;
                assert_eq!(check(d.as_slice()).unwrap_err().code,ErrorCode::CandidateRejected);
                d.as_mut_slice()[index] = original;
            }
            assert_eq!(verify::empty(curves,points,CANCEL).unwrap_err().code,ErrorCode::CandidateRejected);
            Ok(())
        })
    }).unwrap();
    drop(checked.expect("应有结果"));
    ledger.seal().unwrap();
}
