use super::{check,entry::{budget,execute},map,super::{candidate::Packed,encoding,super::Arena}};
use crate::{
    Disk,LineProjectionFrame as Frame,PublishedLineProjection as Projection,project_published_region,
    publish_disk_union,region_boolean::{DirectedFragment,WORKING_SET_LIMIT,publish_integer_contours},
};
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode,ErrorStage,Result};
use cosmos_numeric::QuadraticBranch;
use cosmos_pointset::{Point,RawPoint32};
use cosmos_runtime::{LedgerState,ResourceLedger};

const NONE: CancellationToken<'static> = CancellationToken::empty();
const FRAME: Frame<'static> = Frame::from_integers([1,3],[1,1]);

fn disk() -> Result<Projection> {
    let center = Point::try_from_i32(RawPoint32::new(5,3))?;
    let circle = publish_disk_union(&[Disk {center,diameter_nm:4}],NONE,0)?;
    Ok(project_published_region(&circle,FRAME,NONE,0)?.0)
}

fn sealed(ledger: &ResourceLedger) {
    let s = ledger.snapshot();
    assert_eq!((s.state,s.pending,s.used),(LedgerState::Sealed,0,s.exit));
}

#[test]
fn a_sorted_correctly_packed_interval_with_the_opposite_branch_is_rejected() -> Result<()> {
    let circle = disk()?;
    // [2−√2,2+√2] 与 [3/2,5] 并为 [2−√2,5]。把左侧换成 2+√2 仍为合法正长区间。
    let corners = [[3,4],[6,4],[6,8],[3,8]];
    let edges: [_;4] = std::array::from_fn(|i| DirectedFragment::Segment { start:corners[i],end:corners[(i+1)%4] });
    let area = publish_integer_contours(&[&edges],None,NONE,0)?;
    let source = circle.unite(&project_published_region(&area,FRAME,NONE,0)?.0)?;
    let old = source.interval(0).unwrap();
    let wrong = circle.interval(0).unwrap().end;
    assert!(matches!(old.start.radical(),Some((QuadraticBranch::Negative,_))));
    assert!(matches!(wrong.radical(),Some((QuadraticBranch::Positive,_))));
    let ledger = budget(&source,NONE,0,WORKING_SET_LIMIT)?;
    {
        let mut w = Arena::new(&ledger,NONE)?;
        let x = map::endpoint(&mut w,wrong)?;
        let y = map::endpoint(&mut w,old.end)?;
        assert_eq!(x.compare(&mut w,y)?,core::cmp::Ordering::Less);
        let left = map::endpoint(&mut w,old.start)?;
        let two = super::super::super::Scalar::integer(&mut w,2)?;
        let pos = x.sub(&mut w,two)?.square(&mut w)?;
        let neg = left.sub(&mut w,two)?.square(&mut w)?;
        assert_eq!(pos.compare(&mut w,neg)?,core::cmp::Ordering::Equal);
        let mut packed = Packed::new(&w,1)?;
        packed.push(&w,[x,y])?;
        let f = source.frame()?;
        let inputs = [f.origin[0],f.origin[1],f.direction[0],f.direction[1]].map(Into::into);
        let words = encoding::freeze(&mut w,inputs,packed.spans.as_slice(),|r| packed.records(r),|_| {})?;
        drop(w);
        let mut audit = Arena::new(&ledger,NONE)?;
        let err = check::verify(&mut audit,&source,&packed,words.as_slice()).unwrap_err();
        assert_eq!(err.code,ErrorCode::CandidateRejected);
    }
    ledger.seal()?;
    sealed(&ledger);
    Ok(())
}

#[test]
fn damaged_frame_formula_and_singleton_flag_are_rejected_before_transfer() -> Result<()> {
    let source = disk()?;
    for fault in 0..3 {
        let ledger = budget(&source,NONE,0,WORKING_SET_LIMIT)?;
        let err = execute(&source,&ledger,NONE,|words| {
            assert_eq!(words[0],1);
            // 单行有 7 个偏移和 1 个单点位。第一行从帧四个有理分量后开始。
            let data = 9;
            let first = data + words[5] as usize;
            match fault {
                0 => words[data+3] = 7,
                1 => words[first+1] = u32::MAX,
                _ => words[8] = 1,
            }
        },|| panic!("损坏结果不得发布")).err().unwrap();
        assert_eq!(err.code,ErrorCode::CandidateRejected);
        sealed(&ledger);
    }
    Ok(())
}

#[test]
fn budget_and_commit_cancellation_release_the_candidate() -> Result<()> {
    let source = disk()?;
    let state = CancellationState::new();
    let token = state.token();
    let full = budget(&source,token,0,WORKING_SET_LIMIT)?;
    let (_,cost) = execute(&source,&full,token,|_| {},|| {})?;
    assert_eq!(cost.borrowed_bytes,source.allocation_bytes()+size_of::<Projection>() as u64
        +token.borrowed_state_bytes() as u64);
    let peak = cost.peak_controlled_bytes;
    let low = budget(&source,token,0,peak-1)?;
    let err = execute(&source,&low,token,|_| {},|| panic!("超预算交付")).err().unwrap();
    assert_eq!(err.code,ErrorCode::BudgetExceeded);
    sealed(&low);
    let exact = budget(&source,token,0,peak)?;
    let err = execute(&source,&exact,token,|_| {},|| state.request_cancel()).err().unwrap();
    assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    sealed(&exact);
    Ok(())
}
