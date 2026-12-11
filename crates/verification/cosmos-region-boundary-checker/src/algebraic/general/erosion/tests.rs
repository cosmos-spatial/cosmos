use super::*;
use crate::{DirectedFragment,publish_integer_contours};
use cosmos_foundation::ErrorCode;
use cosmos_intersection::ArcDirection::Counterclockwise;
use cosmos_runtime::LedgerState;

const CANCEL:CancellationToken<'static>=CancellationToken::empty();

fn ring(vertices:[[i32;2];4])->[DirectedFragment;4] {
    core::array::from_fn(|i|DirectedFragment::Segment {start:vertices[i],end:vertices[(i+1)%4]})
}

fn rect([x,y]:[i32;2],[u,v]:[i32;2])->[DirectedFragment;4] {
    ring([[x,y],[u,y],[u,v],[x,v]])
}

fn disk([x,y]:[i32;2],r:i32)->[DirectedFragment;2] {
    let (a,b)=([x-r,y],[x+r,y]);
    [[a,b],[b,a]].map(|[start,end]|DirectedFragment::Arc {start,end,center:[x,y],direction:Counterclockwise})
}

fn ledger(source:&PublishedRegion,limit:u64)->ResourceLedger {
    let borrowed=source.borrowed_bytes().unwrap()+size_of::<CancellationState>() as u64;
    ResourceLedger::new(borrowed,fixed_control(false,true,0).unwrap(),limit,limit).unwrap()
}

#[test]
fn three_distinct_dimensions_transfer_together_or_release_on_final_cancellation() {
    let shell=rect([0,0],[10,10]);
    let corridor=rect([20,0],[30,4]);
    let dot=disk([40,2],2);
    let source=publish_integer_contours(&[&shell,&corridor,&dot],None,CANCEL,0).unwrap();
    let ample=ledger(&source,WORKING_SET_LIMIT);
    let exact=execute(&source,2,false,CANCEL,&ample,||{},|_|{}).unwrap();
    assert_eq!((exact.area.piece_count(),exact.curves.len(),exact.points.len()),(4,1,1));
    let complete=ample.snapshot();
    assert_eq!(complete.state,LedgerState::ClosedWithResult);
    assert!(complete.used>complete.exit);
    let tight=ledger(&source,complete.high_water-1);
    let error=execute(&source,2,false,CANCEL,&tight,||panic!("失败准备不进入终裁"),|_|{}).err().unwrap();
    assert_eq!(error.code,ErrorCode::BudgetExceeded);
    let state=CancellationState::new();
    let final_ledger=ledger(&source,complete.high_water);
    let error=execute(&source,2,false,state.token(),&final_ledger,||state.request_cancel(),|_|{}).err().unwrap();
    assert_eq!((error.code,error.stage,error.input_index),(ErrorCode::Cancelled,Some(ErrorStage::Commit),None));
    assert_eq!(final_ledger.snapshot().high_water,complete.high_water);
    for end in [tight.snapshot(),final_ledger.snapshot()] {
        assert_eq!((end.state,end.used,end.pending),(LedgerState::Sealed,end.exit,0));
    }
    drop(source);
    let PublishedErosion {area,curves,points}=exact;
    drop(area);
    assert!(curves.piece(0).is_some());
    drop(curves);
    assert!(points.point(0).is_some());
    std::println!("分维移交样例 4 面片、1 余线、1 孤点。受控峰值 {} 字节，冻结净存储 {} 字节",
        complete.high_water,complete.used-complete.exit);
}

#[test]
fn mid_call_cancellation_carries_the_known_stage_and_seals_the_real_ledger() {
    let shell=rect([0,0],[10,10]);
    let source=publish_integer_contours(&[&shell],None,CANCEL,0).unwrap();
    let cases=[
        ("生成",ErrorStage::CandidateValidation),
        ("来源核验",ErrorStage::CandidateConstruction),
        ("排列",ErrorStage::CandidateValidation),
        ("开面与游走",ErrorStage::CandidateConstruction),
        ("面积冻结",ErrorStage::CandidateValidation),
    ];
    for (hook,expected) in cases {
        let book=ledger(&source,WORKING_SET_LIMIT);
        let state=CancellationState::new();
        let error=execute(&source,2,false,state.token(),&book,||panic!("中途取消不进入终裁"),|stage| {
            if stage==hook {state.request_cancel();}
        }).err().unwrap();
        assert_eq!((error.code,error.stage,error.input_index),(ErrorCode::Cancelled,Some(expected),None),"{hook}");
        let end=book.snapshot();
        assert!(end.high_water>end.borrowed+end.exit);
        assert_eq!((end.state,end.used,end.pending),(LedgerState::Sealed,end.exit,0));
    }
    let tagged=cosmos_foundation::Error {code:ErrorCode::Cancelled,stage:Some(ErrorStage::InputValidation),input_index:Some(7)};
    let untagged=cosmos_foundation::Error {stage:None,..tagged};
    let budget=cosmos_foundation::Error {code:ErrorCode::BudgetExceeded,..untagged};
    let map=cancel_at(ErrorStage::CandidateValidation);
    assert_eq!(map(tagged),tagged);
    assert_eq!(map(untagged),cosmos_foundation::Error {stage:Some(ErrorStage::CandidateValidation),..untagged});
    assert_eq!(map(budget),budget);
}

#[test]
fn open_block_checker_rejects_a_missing_actual_arc_subdivision_disk() {
    let source=publish_integer_contours(&[&disk([0,0],4)],None,CANCEL,0).unwrap();
    let ledger=ledger(&source,WORKING_SET_LIMIT);
    let mut g=Geometry::new(&ledger,CANCEL).unwrap();
    let f=Fragments::neighborhood(&source,2,true,&mut g,&ledger).unwrap();
    check::check_open(&mut g,&source,2,&f,&ledger).unwrap();
    let missing=f.blocks.as_slice().iter().position(|b|matches!(b.kind,BlockKind::ArcSubdivisionCap(_))).unwrap();
    let [begin,end]=f.blocks.as_slice()[missing].range;
    let shift=|i| if i>=end {i-(end-begin)}else{i};
    let mut invalid=Fragments::empty(&ledger).unwrap();
    invalid.carriers.extend(f.carriers.as_slice(),CANCEL).unwrap();
    invalid.pieces.extend(&f.pieces.as_slice()[..begin],CANCEL).unwrap();
    invalid.pieces.extend(&f.pieces.as_slice()[end..],CANCEL).unwrap();
    for (i,b) in f.blocks.as_slice().iter().copied().enumerate() {
        if i==missing {continue;}
        let kind=match b.kind {
            BlockKind::Sector(parent)=>BlockKind::Sector(shift(parent)),
            BlockKind::ArcSubdivisionCap(parent)=>BlockKind::ArcSubdivisionCap(shift(parent)),
            rest=>rest,
        };
        invalid.blocks.push(super::super::generate::Block {kind,source:b.source,range:b.range.map(shift)},CANCEL).unwrap();
    }
    assert_eq!(invalid.pieces.len()+4,f.pieces.len());
    assert_eq!(check::check_open(&mut g,&source,2,&invalid,&ledger).unwrap_err().code,ErrorCode::CandidateRejected);
}
