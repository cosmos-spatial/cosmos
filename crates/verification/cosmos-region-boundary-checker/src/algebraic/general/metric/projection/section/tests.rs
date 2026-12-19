use cosmos_region_boundary::line_section::Mark;
use super::entry::{budget,execute};
use crate::{
    LineProjectionFrame as Frame, PublishedRegionRef::Algebraic, publish_round_union,
    region_boolean::WORKING_SET_LIMIT, segment_profile::{ClearanceSupport,RoundSupport},
};
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,ErrorStage};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::IntegerSign;
use cosmos_pointset_checker::{Point,RawPoint32};
use cosmos_runtime::{LedgerState,ResourceLedger};

const NONE: CancellationToken<'static> = CancellationToken::empty();

fn material() -> crate::PublishedAlgebraicRegion {
    let disks = [0,12].map(|x| RoundSupport {
        support: ClearanceSupport::Point(Point::try_from_i32(RawPoint32::new(x,0)).unwrap()), diameter_nm:6,
    });
    publish_round_union(&disks,NONE,0).unwrap()
}

fn closed(ledger: &ResourceLedger) {
    let s = ledger.snapshot();
    assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
}

#[test]
fn wrong_root_branch_arc_selection_order_and_closed_rows_cannot_publish() {
    let region = material();
    let source = Algebraic(&region);
    let axis = Frame::from_integers([0,1],[1,0]);
    for fault in 0..8 {
        let book = budget(source,axis,NONE,0,WORKING_SET_LIMIT).unwrap();
        let error = execute(source,axis,&book,NONE,|roots,order,rows| {
            assert_eq!(rows.len(),2);
            match fault {
                // 另一支仍满足圆方程。该片根序及支号必须独立核对。
                0 => roots[0].value = roots[1].value,
                1 => roots.iter_mut().find(|r| r.mark==Mark::Outside).unwrap().mark = Mark::Contact,
                2 => order[1] = order[0],
                3 => order.reverse(),
                // 两个仍有序的闭区间，中间少一段本应占用的参数。
                4 => rows[0][1] = rows[0][0],
                5 => rows[0][1] = rows[1][0],
                _ => {}
            }
        },|words| {
            // 两行，九个偏移和两个单点标志。实际目录和实际字必须在重放前核实。
            assert_eq!(words[0],2);
            match fault {
                6 => words[10] = 1,
                7 => {
                    let first = 12 + words[5] as usize;
                    words[first+1] = u32::MAX;
                }
                _ => {}
            }
        },|| panic!("损坏的截面不得提交")).err().unwrap();
        assert_eq!(error.code,ErrorCode::CandidateRejected,"损坏项 {fault}");
        closed(&book);
    }
}

#[test]
fn section_shares_frame_limbs_and_returns_all_storage_at_failure_or_commit_cancel() {
    let region = material();
    let source = Algebraic(&region);
    let one = [1u32];
    let q = RationalInputLimbs {sign:IntegerSign::Positive,numerator:&one,denominator:&one};
    let axis = Frame::from_limbs([q;2],[q;2]);
    let state = CancellationState::new();
    let token = state.token();
    let book = budget(source,axis,token,0,WORKING_SET_LIMIT).unwrap();
    let (result,cost) = execute(source,axis,&book,token,|_,_,_|{},|_|{},||{}).unwrap();
    assert_eq!(cost.borrowed_bytes,region.borrowed_bytes().unwrap()+4+token.borrowed_state_bytes() as u64);
    assert_eq!(cost.projected_edge_count,region.piece_count());
    assert_eq!(result.interval_count(),1);
    assert_eq!(book.snapshot().state,LedgerState::ClosedWithResult);
    let peak = cost.peak_controlled_bytes;
    let low = budget(source,axis,token,0,peak-1).unwrap();
    let e = execute(source,axis,&low,token,|_,_,_|{},|_|{},||panic!("不足不得发布")).err().unwrap();
    assert_eq!(e.code,ErrorCode::BudgetExceeded);
    closed(&low);
    let full = budget(source,axis,token,0,peak).unwrap();
    let e = execute(source,axis,&full,token,|_,_,_|{},|_|{},||state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(full.snapshot().high_water,peak);
    closed(&full);
    std::println!("双盘斜截面受控峰值 {peak} 字节");
}
