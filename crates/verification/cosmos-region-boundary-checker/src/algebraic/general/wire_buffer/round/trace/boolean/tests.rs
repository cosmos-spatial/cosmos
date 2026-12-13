use super::*;
use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_runtime::LedgerState;
use crate::segment_profile::ClearanceSupport;
use cosmos_pointset_checker::{Point,RawPoint32};

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

fn disk() -> RoundSupport {
    let p = Point::try_from_i32(RawPoint32::new(0,0)).unwrap();
    RoundSupport { support: ClearanceSupport::Point(p), diameter_nm: 8 }
}

#[test]
fn side_lengths_directions_and_local_ids_must_match_the_real_passes() {
    let both = [disk(),disk()];
    let inputs = [&both[..];2];
    let ledger = budget(inputs,CANCEL,0,WORKING_SET_LIMIT).unwrap();
    overlay::with_overlay(inputs,Some(Op::Union),CANCEL,&ledger,|g,f,a,coverage,split| {
        let sides = Sides { split,lengths:[2,2],coverage };
        with_area(g,f,a,coverage,&ledger,|_,b,runs,_area| {
            let (mut words,selected) = encode::draft(a,b,runs,f,Some(sides),&ledger,CANCEL)?;
            let check = |table: &[u32]| super::super::verify::check(
                a,b,runs,f,Some(sides),table,selected.as_slice(),&ledger,CANCEL,
            );
            check(words.as_slice())?;
            let base = 4+runs.edges.len()+2*b.edges.len();
            assert_eq!(&words.as_slice()[base..base+6],&[2,0,0,1,0,1]);
            for (pos,value) in [(0,0),(0,1),(0,3),(0,5),(1,1),(1,2),(1,4),(2,1),(3,0),(4,2),(5,0)] {
                let old = words.as_slice()[base+pos];
                words.as_mut_slice()[base+pos] = value;
                assert_eq!(check(words.as_slice()).unwrap_err().code,ErrorCode::CandidateRejected);
                words.as_mut_slice()[base+pos] = old;
            }
            Ok(())
        })
    }).unwrap().unwrap().unwrap();
    ledger.seal().unwrap();
}

#[test]
fn overlapping_inputs_commit_once_and_both_failure_paths_release_every_page() {
    let line = |x| RoundSupport {
        support: ClearanceSupport::Fragment(cosmos_support_checker::DirectedFragment::Segment {
            start:[x,0], end:[x+10,0],
        }),
        diameter_nm: 4,
    };
    let data = [line(0),line(4),line(8)];
    let inputs = [&data[..2],&data[1..]];
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(inputs,token,0,WORKING_SET_LIMIT).unwrap();
    let trace = execute(inputs,Op::Union,token,&full,|| {}).unwrap();
    assert!(trace.0.knots.len() > 0);
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    assert_eq!(full.snapshot().borrowed,(core::mem::size_of_val(&data)+token.borrowed_state_bytes()) as u64);
    drop(trace);
    let peak = full.snapshot().high_water;
    let low = budget(inputs,token,0,peak-1).unwrap();
    let e = execute(inputs,Op::Union,token,&low,|| panic!("预算不足时不提交")).err().unwrap();
    assert_eq!(e.code,ErrorCode::BudgetExceeded);
    let stop = budget(inputs,token,0,peak).unwrap();
    let e = execute(inputs,Op::Union,token,&stop,|| state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water,peak);
    let alias = [&data[..];2];
    let empty = budget(alias,CANCEL,0,WORKING_SET_LIMIT).unwrap();
    assert_eq!(empty.snapshot().borrowed,core::mem::size_of_val(&data) as u64);
    let t = execute(alias,Op::Difference,CANCEL,&empty,|| {}).unwrap();
    assert!(t.0.index.is_none() && t.0.knots.len()==0 && t.region().piece_count()==0);
    for s in [low.snapshot(),stop.snapshot(),empty.snapshot()] {
        assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
    }
    std::println!("双批布尔追溯三份结果受控峰值 {peak} 字节");
}
