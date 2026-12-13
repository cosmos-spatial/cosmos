use super::*;
use crate::{publish_round_union,segment_profile::{ClearanceSupport,RoundSupport}};
use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_pointset_checker::RawPoint32;
use cosmos_runtime::LedgerState;

const CANCEL:CancellationToken<'static> = CancellationToken::empty();

fn p([x,y]:[i32;2]) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }
fn circle(c:[i32;2],q:[i32;2],diameter_nm:u32) -> RoundSupport {
    RoundSupport { support:ClearanceSupport::Circle { center:p(c),through:p(q) },diameter_nm }
}
fn target() -> PublishedAlgebraicRegion {
    let pad = RoundSupport { support:ClearanceSupport::Point(p([0,0])),diameter_nm:10 };
    publish_round_union(&[pad],CANCEL,0).unwrap()
}
fn batch() -> [RoundSupport;7] {
    [
        circle([0,0],[6,8],4),circle([0,0],[0,10],10),circle([0,0],[10,0],11),circle([0,0],[-8,6],5),
        RoundSupport { support:ClearanceSupport::Point(p([0,0])),diameter_nm:1 },
        circle([100,100],[110,100],2),circle([0,0],[3,4],0),
    ]
}

#[test]
fn reject_omissions_spurious_edges_flag_changes_and_missing_exact_or_interval_witnesses() {
    let (area,empty) = (target(),PublishedAlgebraicRegion::empty());
    let inputs = [Input::Algebraic(&area),Input::Algebraic(&empty)];
    let index = super::super::published_region_connectivity(inputs[0],CANCEL,0).unwrap();
    assert_eq!(index.piece_count(),2);
    let qs = batch();
    let ledger = strokes::budget(&index,&qs,CANCEL,0,WORKING_SET_LIMIT,Query::Clearances(3)).unwrap();
    {
        let mut g = Geometry::new(&ledger,CANCEL).unwrap();
        let (f,split) = source::stage(&mut g,inputs,&ledger).unwrap();
        source::verify(&mut g,&f,split,inputs).unwrap();
        axes::check_support(&mut g,&f).unwrap();
        let grid = Grid::supports(&mut g,&f,&qs,3,&ledger).unwrap();
        grid.check_supports(&mut g,&f,&qs,3).unwrap();
        let verify = |words:&[u32]| nearby_check::verify(&g,&f,&grid,&index,&qs,words,3,&ledger);
        let good = [
            0,2,4,6,8,8,8,8,
            0,1,3, 1,1,3, 0,1,0, 1,1,0, 0,0,0, 1,0,0, 0,2,2, 1,2,2,
        ];
        verify(&good).unwrap();
        let reject = |words:&[u32]| assert_eq!(verify(words).unwrap_err().code,ErrorCode::CandidateRejected);
        reject(&good[..31]);
        reject(&[0;8]);
        for (i,value) in [
            (0,1),(1,3),(5,7),(7,9),(8,1),(11,2),(9,2),(10,2),(10,4),(15,0),
            (16,1),(21,1),(22,1),(24,1),(27,1),(28,1),(28,3),(31,0),
        ] {
            let mut bad = good;
            bad[i] = value;
            reject(&bad);
        }
        // 结构仍合法，分别漏报一个等号命中或多报一个近侧、远侧和零径记录。
        let mut missing = good.to_vec();
        missing.drain(11..14);
        for v in &mut missing[1..8] { *v-=1; }
        reject(&missing);
        for q in 4..7 {
            let mut extra = good.to_vec();
            extra.extend_from_slice(&[0,1,3]);
            for v in &mut extra[q+1..8] { *v+=1; }
            reject(&extra);
        }
    }
    ledger.seal().unwrap();
}

#[test]
fn all_nearby_edges_report_respects_the_exact_peak_and_rolls_back_last_cancellation() {
    let area = target();
    let index = super::super::published_region_connectivity(Input::Algebraic(&area),CANCEL,0).unwrap();
    let qs = batch();
    let query = Query::Clearances(3);
    let state = CancellationState::new();
    let token = state.token();
    let budget = |limit| strokes::budget(&index,&qs,token,0,limit,query).unwrap();
    let full = budget(WORKING_SET_LIMIT);
    let out = strokes::execute(&index,&qs,token,&full,query,|| {}).unwrap();
    use RoundSegmentPlacement::*;
    for (i,k) in [Disjoint,Touches,Straddles,Disjoint,StrictlyInside,Disjoint,Empty].into_iter().enumerate() {
        assert_eq!(out.0.get(i),Some(k));
    }
    assert_eq!(&out.1.unwrap().as_slice()[..8],&[0,2,4,6,8,8,8,8]);
    let bytes = area.borrowed_bytes().unwrap()+index.index_bytes().unwrap()
        +(size_of_val(&qs)+token.borrowed_state_bytes()) as u64;
    assert_eq!(full.snapshot().borrowed,bytes);
    assert_eq!(full.snapshot().state,LedgerState::ClosedWithResult);
    let peak = full.snapshot().high_water;
    let low = budget(peak-1);
    let e = strokes::execute(&index,&qs,token,&low,query,|| panic!("不得提交")).err().unwrap();
    assert_eq!(e.code,ErrorCode::BudgetExceeded);
    let stop = budget(peak);
    let e = strokes::execute(&index,&qs,token,&stop,query,|| state.request_cancel()).err().unwrap();
    assert_eq!((e.code,e.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water,peak);
    for s in [low.snapshot(),stop.snapshot()] {
        assert_eq!((s.state,s.used,s.pending),(LedgerState::Sealed,s.exit,0));
    }
    std::println!("逐原边有界净距受控峰值 {peak} 字节");
}
