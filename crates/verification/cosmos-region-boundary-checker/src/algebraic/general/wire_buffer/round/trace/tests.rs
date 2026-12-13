use super::*;
use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_runtime::LedgerState;
use cosmos_support_checker::DirectedFragment;
use crate::segment_profile::ClearanceSupport;

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

fn line(x: i32) -> RoundSupport {
    RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Segment { start:[x,0], end:[x+10,0] }),
        diameter_nm: 4,
    }
}

#[test]
fn two_or_three_pages_commit_together_or_leave_no_pending_borrow() {
    let data = [line(0),line(4),line(4)];
    // 四边框外角各一条四分之一圆弧，内角是直边交点，无额外切点。
    let points = [[0,0],[10,0],[10,10],[0,10]];
    let frame: [_; 4] = core::array::from_fn(|i| RoundSupport {
        support: ClearanceSupport::Fragment(DirectedFragment::Segment {
            start: points[i], end: points[(i+1)%4],
        }),
        diameter_nm: 4,
    });
    for (input,has_knots) in [(&frame[..],false),(&data[..],true)] {
        let state = CancellationState::new();
        let token = state.token();
        let full = budget(input, token, 0, WORKING_SET_LIMIT).unwrap();
        let trace = execute(input, token, &full, || {}).unwrap();
        assert_eq!(trace.0.knots.len() > 0, has_knots);
        assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
        assert_eq!(full.snapshot().borrowed,(core::mem::size_of_val(input)+token.borrowed_state_bytes()) as u64);
        drop(trace);
        let peak = full.snapshot().high_water;
        let low = budget(input, token, 0, peak-1).unwrap();
        let e = execute(input, token, &low, || panic!("预算不足时不提交")).err().unwrap();
        assert_eq!(e.code,ErrorCode::BudgetExceeded);
        let stop = budget(input, token, 0, peak).unwrap();
        let e = execute(input, token, &stop, || state.request_cancel()).err().unwrap();
        assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
        assert_eq!(stop.snapshot().high_water,peak);
        for s in [low.snapshot(),stop.snapshot()] {
            assert_eq!((s.state,s.used,s.pending), (LedgerState::Sealed,s.exit,0));
        }
        std::println!("边界追溯 {} 项输入受控峰值 {peak} 字节",input.len());
    }
}

#[test]
fn wrong_labels_ranges_and_cuts_cannot_certify() {
    let input = [line(0),line(4),line(4)];
    let ledger = budget(&input,CANCEL,0,WORKING_SET_LIMIT).unwrap();
    let mut g = Geometry::new(&ledger,CANCEL).unwrap();
    let f = bound_blocks(&mut g,[&input,&[]],3,&ledger).unwrap();
    with_prepared_boundary(&mut g,&f,&ledger,CANCEL, |_,a,b,runs,_area| {
        let (mut words,mut selected) = encode::draft(a,b,runs,&f,None,&ledger,CANCEL)?;
        let check = |table: &[u32], bits: &[bool]| verify::check(a,b,runs,&f,None,table,bits,&ledger,CANCEL);
        check(words.as_slice(),selected.as_slice())?;
        let m = runs.edges.len();
        let n = b.edges.len();
        let ends = 2+m+1;
        let knot = words.as_slice()[ends..ends+n].iter().position(|&k| k != u32::MAX).unwrap();
        let labels = ends+2*n+1;
        let source = words.as_slice()[labels];
        for (pos,value) in [(2,1), (3,0), (ends+knot,u32::MAX), (ends+knot,n as u32),
                            (ends+n+1,0), (labels,(source+1)%3)] {
            let saved = words.as_slice()[pos];
            words.as_mut_slice()[pos] = value;
            assert_eq!(check(words.as_slice(),selected.as_slice()).unwrap_err().code,ErrorCode::CandidateRejected);
            words.as_mut_slice()[pos] = saved;
        }
        let cut = selected.as_slice().iter().position(|&x| x).unwrap();
        selected.as_mut_slice()[cut] = false;
        assert_eq!(check(words.as_slice(),selected.as_slice()).unwrap_err().code,ErrorCode::CandidateRejected);
        Ok(())
    }).unwrap();
}
