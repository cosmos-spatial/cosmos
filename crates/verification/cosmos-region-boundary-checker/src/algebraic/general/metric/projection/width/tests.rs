use super::{ProjectionMinimum as Minimum, ProjectionWidthKind::*, entry::{budget,execute}, input::Input};
use crate::{
    LineProjectionFrame as Frame,PublishedLineProjection as Projection,project_published_region,
    region_boolean::{DirectedFragment,WORKING_SET_LIMIT,publish_integer_contours},
};
use core::{cmp::Ordering::{Equal,Greater},mem::size_of_val};
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,ErrorStage,Result};
use cosmos_runtime::{LedgerState,ResourceLedger};

const NONE: CancellationToken<'static> = CancellationToken::empty();

fn bands() -> Result<Projection> {
    let make = |a,b| {
        let corners = [[a,0],[b,0],[b,3],[a,3]];
        core::array::from_fn::<_,4,_>(|i| DirectedFragment::Segment {start:corners[i],end:corners[(i+1)%4]})
    };
    let rows = [make(0,5),make(7,10),make(12,15)];
    let area = publish_integer_contours(&[&rows[0],&rows[1],&rows[2]],None,NONE,0)?;
    Ok(project_published_region(&area,Frame::from_integers([0,0],[3,0]),NONE,0)?.0)
}

fn sealed(ledger: &ResourceLedger) {
    let s = ledger.snapshot();
    assert_eq!((s.state,s.pending,s.used),(LedgerState::Sealed,0,s.exit));
}

#[test]
fn a_valid_later_minimum_wrong_rank_count_or_missing_answer_is_rejected() -> Result<()> {
    let line = bands()?;
    let algebraic = line.to_algebraic()?;
    let hit = Minimum {first_index:1,tie_count:2,order:Equal};
    for input in [Input::Ordinary(&line),Input::Algebraic(&algebraic)] {
        for wrong in [
            None,Some(Minimum {first_index:0,order:Greater,tie_count:1}),
            Some(Minimum {first_index:2,..hit}),Some(Minimum {first_index:usize::MAX,..hit}),
            Some(Minimum {tie_count:1,..hit}),Some(Minimum {order:Greater,..hit}),
        ] {
            let ledger = budget(input,NONE,0,WORKING_SET_LIMIT)?;
            let error = execute(input,Occupied,3,&ledger,NONE,|candidate| {
                assert_eq!(*candidate,Some(hit));
                *candidate = wrong;
            },|| panic!("错误最小值不得交付")).unwrap_err();
            assert_eq!(error.code,ErrorCode::CandidateRejected);
            sealed(&ledger);
        }
    }
    Ok(())
}

#[test]
fn controlled_peak_one_byte_short_and_commit_cancel_use_the_same_owner() -> Result<()> {
    let line = bands()?;
    let algebraic = line.to_algebraic()?;
    for (input,borrowed) in [
        (Input::Ordinary(&line),line.allocation_bytes()+size_of_val(&line) as u64),
        (Input::Algebraic(&algebraic),algebraic.allocation_bytes()+size_of_val(&algebraic) as u64),
    ] {
        let state = CancellationState::new();
        let token = state.token();
        let run = |ledger:&ResourceLedger,stop:bool| {
            execute(input,InternalGap,2,ledger,token,|_| {},|| { if stop { state.request_cancel(); } })
        };
        let full = budget(input,token,0,WORKING_SET_LIMIT)?;
        let (hit,cost) = run(&full,false)?;
        assert_eq!(hit,Some(Minimum {first_index:0,tie_count:2,order:Equal}));
        assert_eq!((cost.projected_edge_count,cost.result_allocation_bytes),(0,0));
        assert_eq!(cost.borrowed_bytes,borrowed+token.borrowed_state_bytes() as u64);
        sealed(&full);
        let peak = cost.peak_controlled_bytes;
        let low = budget(input,token,0,peak-1)?;
        assert_eq!(run(&low,false).unwrap_err().code,ErrorCode::BudgetExceeded);
        sealed(&low);
        let exact = budget(input,token,0,peak)?;
        let e = run(&exact,true).unwrap_err();
        assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
        assert_eq!(exact.snapshot().high_water,peak);
        sealed(&exact);
        std::println!("最小宽度查询代数输入={} 受控峰值 {peak} 字节",matches!(input,Input::Algebraic(_)));
    }
    Ok(())
}
