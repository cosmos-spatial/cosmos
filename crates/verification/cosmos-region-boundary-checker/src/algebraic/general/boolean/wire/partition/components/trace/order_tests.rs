use super::*;
use crate::published_region_connectivity;
use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_intersection::ContourClosure;
use cosmos_runtime::LedgerState;
use cosmos_support_checker::{DirectedContour,DirectedFragment as Edge,publish_integer_support};

const EMPTY:CancellationToken<'static> = CancellationToken::empty();

fn path(segments:&[[i32;2]]) -> PublishedSupport {
    let edges:Vec<_> = segments.iter().map(|&[a,b]| Edge::Segment { start:[a,3],end:[b,3] }).collect();
    let contours:Vec<_> = edges.iter().map(|e| DirectedContour {
        fragments:core::slice::from_ref(e),closure:ContourClosure::Open,
    }).collect();
    publish_integer_support(&contours,EMPTY,0).unwrap()
}

#[test]
fn reject_wrong_header_repetition_direction_and_locally_disconnected_permutation() -> Result<()> {
    let (_,r) = super::super::super::tests::sample();
    let w = path(&[[1,7],[5,3]]);
    let index = published_region_connectivity(Input::Legacy(&r),EMPTY,0)?;
    let trace = trace_wire_sources(&w,&index,EMPTY,0)?;
    assert_eq!(trace.len(),3);
    let ledger = order::budget(&trace,EMPTY,0,WORKING_SET_LIMIT)?;
    {
        let (rows,claims) = traversal::build(&trace,EMPTY,&ledger,false)?;
        let words = rows.as_slice();
        let map = claims.as_slice();
        assert_eq!(&words[..3],&[0,3,4]);
        assert_eq!(map.len(),4);
        let check = |data:&[u64],ids:&[usize]| verify_order::check(&trace,data,ids,EMPTY,&ledger);
        check(words,map)?;
        let reject = |data:&[u64],ids:&[usize]| {
            assert_eq!(check(data,ids).unwrap_err().code,ErrorCode::CandidateRejected);
        };
        reject(&words[..words.len()-1],map);
        for k in [0,1,2,3,4,5,6,7,10,18] {
            let mut bad = words.to_vec();
            bad[k]^=1;
            reject(&bad,map);
        }
        let mut bad = map.to_vec();
        bad[0]=bad[1];
        reject(words,&bad);
        bad[0]=usize::MAX;
        reject(words,&bad);
        // 两个区间都有一行，同时调换核销映射，覆盖和首行仍成立，唯有行进顺序断开。
        let mut swapped = words.to_vec();
        swapped.swap(5,9);
        let inverse:Vec<_> = map.iter().map(|&slot| if slot<2 { slot^1 } else { slot }).collect();
        reject(&swapped,&inverse);
    }
    ledger.seal()?;
    Ok(())
}

#[test]
fn repeated_traversals_share_the_same_material_cut_rows() -> Result<()> {
    let (_,r) = super::super::super::tests::sample();
    let w = path(&[[-2,10];32]);
    let index = published_region_connectivity(Input::Legacy(&r),EMPTY,0)?;
    let trace = trace_wire_sources(&w,&index,EMPTY,0)?;
    assert_eq!(trace.len(),3);
    let ledger = order::budget(&trace,EMPTY,0,WORKING_SET_LIMIT)?;
    {
        let (rows,ids) = traversal::build(&trace,EMPTY,&ledger,false)?;
        assert_eq!(ids.as_slice().len(),32);
        assert_eq!(rows.as_slice().len(),33+4*32);
        assert_eq!(rows.as_slice()[32],96);
        verify_order::check(&trace,rows.as_slice(),ids.as_slice(),EMPTY,&ledger)?;
    }
    ledger.seal()?;
    let output = trace.source_order(EMPTY,0)?;
    assert_eq!(output.len(),96);
    for s in 0..32 {
        assert_eq!(output.source_range(s),Some(3*s..3*s+3));
        for k in 0..3 {
            let visit = output.get(3*s+k).unwrap();
            assert_eq!((visit.source,visit.row),(s,k));
        }
    }
    Ok(())
}

#[test]
fn ledger_includes_borrowed_geometry_once_and_rolls_back_through_the_last_commit() -> Result<()> {
    let (_,r) = super::super::super::tests::sample();
    let w = path(&[[-2,10],[7,0],[1,3]]);
    let index = published_region_connectivity(Input::Legacy(&r),EMPTY,0)?;
    let trace = trace_wire_sources(&w,&index,EMPTY,0)?;
    let state = CancellationState::new();
    let token = state.token();
    let budget = |limit| order::budget(&trace,token,0,limit);
    let full = budget(WORKING_SET_LIMIT)?;
    let got = order::execute(&trace,token,&full,|| {})?;
    let mut bytes = w.borrowed_bytes()?+r.borrowed_bytes()?+index.index_bytes()?+token.borrowed_state_bytes() as u64;
    bytes += (size_of::<PublishedWireSourcePartition<'_>>()-size_of::<PublishedErosionCurves>()) as u64;
    bytes += trace.curves.borrowed_bytes()?;
    for w in trace.tables.as_ref().unwrap() { bytes+=w.allocation_bytes(); }
    assert_eq!(full.snapshot().borrowed,bytes);
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    // 移交后账中 U−E 是目录含共享控制的完整字节，后续只读查询不再借用建表时的取消状态。
    let moved = full.snapshot().used - full.snapshot().exit;
    assert_eq!(got.borrowed_bytes()?, bytes - token.borrowed_state_bytes() as u64
        + core::mem::size_of_val(&got) as u64 + moved);
    let peak = full.snapshot().high_water;
    let low = budget(peak-1)?;
    let err = order::execute(&trace,token,&low,|| panic!("不得提交")).err().unwrap();
    assert_eq!(err.code,ErrorCode::BudgetExceeded);
    let stop = budget(peak)?;
    let err = order::execute(&trace,token,&stop,|| state.request_cancel()).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water,peak);
    for s in [low.snapshot(),stop.snapshot()] {
        assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
    }
    assert!(got.get(0).is_some() && trace.get(0).is_some());
    std::println!("原始有向经过目录受控峰值 {peak} 字节");
    Ok(())
}

#[test]
fn cancellation_after_admission_precedes_the_first_claim_allocation() -> Result<()> {
    let (_,r) = super::super::super::tests::sample();
    let w = path(&[[-2,10]]);
    let index = published_region_connectivity(Input::Legacy(&r),EMPTY,0)?;
    let trace = trace_wire_sources(&w,&index,EMPTY,0)?;
    let state = CancellationState::new();
    let token = state.token();
    let base = order::budget(&trace,token,0,WORKING_SET_LIMIT)?;
    let limit = base.snapshot().high_water;
    base.seal()?;
    let ledger = order::budget(&trace,token,0,limit)?;
    state.request_cancel();
    let err = order::execute(&trace,token,&ledger,|| panic!("不得提交")).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::CandidateConstruction)));
    let snapshot = ledger.snapshot();
    assert_eq!((snapshot.high_water,snapshot.state,snapshot.used,snapshot.pending),
        (limit,LedgerState::Sealed,snapshot.exit,0));
    Ok(())
}

#[test]
fn contour_tail_rejects_wrong_seams_and_source_ownership() -> Result<()> {
    let wire = path(&[[1,7], [5,3], [0,8]]);
    let words = [0,0, 1,0, 2,0];
    verify_order::contours(&wire, &words, EMPTY)?;
    for (index, value) in [(0,1), (1,1), (2,0), (3,2), (4,3), (5,1)] {
        let mut bad = words;
        bad[index] = value;
        assert_eq!(verify_order::contours(&wire, &bad, EMPTY).unwrap_err().code, ErrorCode::CandidateRejected);
    }
    assert_eq!(verify_order::contours(&wire, &words[..4], EMPTY).unwrap_err().code, ErrorCode::CandidateRejected);
    let state = CancellationState::new();
    state.request_cancel();
    assert_eq!(verify_order::contours(&wire, &words, state.token()).unwrap_err().code, ErrorCode::Cancelled);
    Ok(())
}
