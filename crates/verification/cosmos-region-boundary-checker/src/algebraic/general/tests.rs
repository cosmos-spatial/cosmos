use super::*;
use crate::DirectedFragment;
use cosmos_foundation::ErrorCode;
extern crate std;
mod convex;
mod source_rejection;

const CANCEL:CancellationToken<'static>=CancellationToken::empty();

fn rectangle()->PublishedRegion {
    let vertices=[[0,0],[8,0],[8,5],[0,5]];
    let sides=core::array::from_fn::<_,4,_>(|i|DirectedFragment::Segment {start:vertices[i],end:vertices[(i+1)%4]});
    crate::publish_integer_contours(&[&sides],None,CANCEL,0).unwrap()
}

#[test]
fn concave_slanted_convolution_matches_full_neighbor_blocks_after_coalescing() {
    let points=[[0,0],[13,0],[12,10],[8,10],[7,3],[4,4],[5,10],[0,12]];
    let lines=core::array::from_fn::<_,8,_>(|i|DirectedFragment::Segment {start:points[i],end:points[(i+1)%8]});
    let source=crate::publish_integer_contours(&[&lines],None,CANCEL,0).unwrap();
    let accelerated=offset_published_region(&source,2,CANCEL).unwrap();
    let book=ledger(&source,WORKING_SET_LIMIT);
    let result={
        let mut geo=geometry::Geometry::new(&book,CANCEL).unwrap();
        let fragments=generate::Fragments::generate_full(&source,2,&mut geo,&book).unwrap();
        prepare_fragments(&source,2,&mut geo,&fragments,&book).unwrap()
    };
    let frozen=result.finish_for_return().map_err(|(error,_)|error).unwrap();
    let a=accelerated.general().unwrap().unwrap();
    let b=Packed::read(frozen.as_slice()).unwrap();
    assert_eq!((a.len(),a.walks),(b.len(),b.walks));
    let compare=ledger(&source,WORKING_SET_LIMIT);
    let mut exact=evaluate::Evaluator::new(&compare,CANCEL);
    for i in 0..a.len() {
        let u=a.edge(i).unwrap();
        let v=b.edge(i).unwrap();
        assert_eq!((u.successor,u.walk),(v.successor,v.walk));
        assert_eq!(u.arc.as_ref().map(core::mem::discriminant),v.arc.as_ref().map(core::mem::discriminant));
        for (a,b) in u.ends.into_iter().flatten().zip(v.ends.into_iter().flatten()) {
            assert_eq!(exact.compare_views(a,b).unwrap(),core::cmp::Ordering::Equal);
        }
        if u.arc.is_some() {
            for (a,b) in u.carry.into_iter().zip(v.carry) {
                assert_eq!(exact.compare_views(a,b).unwrap(),core::cmp::Ordering::Equal);
            }
        }
    }
}

fn ledger(source:&PublishedRegion,limit:u64) -> ResourceLedger {
    let borrowed=source.borrowed_bytes().unwrap()+size_of::<CancellationState>() as u64;
    ResourceLedger::new(borrowed,controls().unwrap(),limit,limit).unwrap()
}

#[test]
fn final_cancellation_and_peak_minus_one_return_all_temporary_charges() {
    let source=rectangle();
    let first=ledger(&source,WORKING_SET_LIMIT);
    let result=execute(&source,1,CANCEL,&first,||{}).unwrap();
    assert!(result.piece_count()>=8);
    drop(result);
    let high=first.snapshot().high_water;
    let tight=ledger(&source,high-1);
    let error=execute(&source,1,CANCEL,&tight,||{}).err().unwrap();
    assert_eq!(error.code,ErrorCode::BudgetExceeded);
    assert_eq!(tight.snapshot().used,controls().unwrap());
    assert_eq!(tight.snapshot().pending,0);

    let cancel=CancellationState::new();
    let final_ledger=ledger(&source,high);
    let error=execute(&source,1,cancel.token(),&final_ledger,||cancel.request_cancel()).err().unwrap();
    assert_eq!(error.code,ErrorCode::Cancelled);
    assert_eq!(final_ledger.snapshot().used,controls().unwrap());
    assert_eq!(final_ledger.snapshot().pending,0);
}

#[test]
fn wrong_source_and_missing_piece_occurrence_are_rejected() {
    let source=rectangle();
    let ledger=ledger(&source,WORKING_SET_LIMIT);
    let mut g=geometry::Geometry::new(&ledger,CANCEL).unwrap();
    let mut fragments=generate::Fragments::generate(&source,1,&mut g,&ledger).unwrap();
    let correct=fragments.blocks.as_slice()[0].source;
    fragments.blocks.as_mut_slice()[0].source=1;
    let error=check::blocks(&mut g,&source,1,&fragments,&ledger).unwrap_err();
    assert_eq!(error.code,ErrorCode::CandidateRejected);
    fragments.blocks.as_mut_slice()[0].source=correct;
    check::blocks(&mut g,&source,1,&fragments,&ledger).unwrap();
    let mut arrangement=events::Arrangement::construct(&mut g,&fragments,&ledger).unwrap();
    arrangement.occurrences.as_mut_slice()[0].fragment=1;
    let error=check::embedding(&mut g,&fragments,&arrangement,&ledger).unwrap_err();
    assert_eq!(error.code,ErrorCode::CandidateRejected);
}
