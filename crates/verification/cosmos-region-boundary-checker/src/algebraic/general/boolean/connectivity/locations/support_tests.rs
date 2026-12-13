use super::*;
use crate::{publish_round_union,segment_profile::{ClearanceSupport,RoundSupport}};
use crate::algebraic::general::metric::{stroke::StrokeTest,stroke_check::StrokeCheck};
use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_intersection::ArcDirection::{self,Clockwise as Cw,Counterclockwise as Ccw};
use cosmos_pointset_checker::RawPoint32;
use cosmos_runtime::LedgerState;
use cosmos_support_checker::DirectedFragment::Arc;

const CANCEL:CancellationToken<'static> = CancellationToken::empty();

fn p([x,y]:[i32;2]) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }
fn circle(c:[i32;2],q:[i32;2],diameter_nm:u32) -> RoundSupport {
    RoundSupport { support:ClearanceSupport::Circle { center:p(c),through:p(q) },diameter_nm }
}
fn arc(center:[i32;2],start:[i32;2],end:[i32;2],direction:ArcDirection,diameter_nm:u32) -> RoundSupport {
    RoundSupport { support:ClearanceSupport::Fragment(Arc { center,start,end,direction }),diameter_nm }
}
fn target() -> PublishedAlgebraicRegion {
    let pad = RoundSupport { support:ClearanceSupport::Point(p([0,0])),diameter_nm:10 };
    publish_round_union(&[pad],CANCEL,0).unwrap()
}
fn batch() -> [RoundSupport;4] {
    [
        circle([0,0],[6,8],4),circle([0,0],[0,-10],10),
        arc([0,0],[10,0],[0,-10],Ccw,11),arc([0,0],[2,0],[0,2],Ccw,1),
    ]
}

#[test]
fn each_quadrant_is_checked_without_reusing_the_other_half_or_a_previous_root() {
    let (area,empty) = (target(),PublishedAlgebraicRegion::empty());
    let inputs = [Input::Algebraic(&area),Input::Algebraic(&empty)];
    let index = super::super::published_region_connectivity(inputs[0],CANCEL,0).unwrap();
    let probes = [
        circle([7,0],[7,5],1),circle([8,0],[5,4],1),circle([10,0],[15,0],1),
        arc([12,0],[9,-4],[9,4],Cw,4),arc([12,0],[9,-4],[9,4],Ccw,4),
        arc([12,0],[9,4],[9,-4],Ccw,4),arc([9,12],[19,12],[9,22],Cw,1),
        arc([3,4],[6,8],[0,0],Cw,10),arc([3,4],[6,8],[0,0],Ccw,10),
        arc([1,1],[4,-3],[4,5],Cw,1),circle([0,0],[3,4],1),
        circle([-29,36],[-33,40],1),
    ];
    let ledger = strokes::budget(&index,&probes,CANCEL,0,WORKING_SET_LIMIT,Query::Gaps(9)).unwrap();
    {
        let mut g = Geometry::new(&ledger,CANCEL).unwrap();
        let (f,split) = source::stage(&mut g,inputs,&ledger).unwrap();
        source::verify(&mut g,&f,split,inputs).unwrap();
        axes::check_support(&mut g,&f).unwrap();
        assert_eq!(f.pieces.len(),4);
        let mut build = StrokeTest::new(&ledger,CANCEL).unwrap();
        let mut check = StrokeCheck::new(&ledger,CANCEL).unwrap();
        let mut seen = [false;3];
        for i in 0..f.pieces.len() {
            for (j,&q) in probes.iter().enumerate() {
                let (cmp,code) = q.produce(&mut build,&g,&f,i,Some(9)).unwrap();
                assert_eq!(q.check(&mut check,&g,&f,i,0).unwrap(),cmp,"片 {i} 原项 {j}");
                seen[match cmp { Ordering::Less=>0,Ordering::Equal=>1,Ordering::Greater=>2 }] = true;
                if code==0 { assert_ne!(cmp,Ordering::Greater); continue; }
                assert_eq!(cmp,Ordering::Greater);
                let m = u32::try_from(code/2).unwrap();
                let lower = q.check(&mut check,&g,&f,i,m).unwrap();
                if code%2==0 { assert_eq!(lower,Ordering::Equal); }
                else {
                    assert_eq!(lower,Ordering::Greater);
                    if m<9 { assert_eq!(q.check(&mut check,&g,&f,i,m+1).unwrap(),Ordering::Less); }
                }
            }
        }
        assert_eq!(seen,[true;3]);
    }
    ledger.seal().unwrap();
}

#[test]
fn check_anchors_coverage_seam_and_frozen_values_against_original_supports() {
    let (area,empty) = (target(),PublishedAlgebraicRegion::empty());
    let inputs = [Input::Algebraic(&area),Input::Algebraic(&empty)];
    let index = super::super::published_region_connectivity(inputs[0],CANCEL,0).unwrap();
    assert_eq!(index.piece_count(),2);
    let qs = batch();
    let ledger = strokes::budget(&index,&qs,CANCEL,0,WORKING_SET_LIMIT,Query::Trace).unwrap();
    {
        let mut g = Geometry::new(&ledger,CANCEL).unwrap();
        let (f,split) = source::stage(&mut g,inputs,&ledger).unwrap();
        source::verify(&mut g,&f,split,inputs).unwrap();
        axes::check_support(&mut g,&f).unwrap();
        let mut points = qs.map(|q| q.anchors().unwrap());
        let frozen = prepare_centers(&mut g,&f,&index,points.as_flattened(),&ledger).unwrap();
        let table = Table::read(8,frozen.as_slice()).unwrap();
        stroke_check::bind(points.as_flattened(),&qs,CANCEL).unwrap();
        points[0][0] = p([0,0]);
        assert_eq!(stroke_check::bind(points.as_flattened(),&qs,CANCEL).unwrap_err().code,ErrorCode::CandidateRejected);
        points[0][0] = p([6,8]);
        points[2].reverse();
        assert_eq!(stroke_check::bind(points.as_flattened(),&qs,CANCEL).unwrap_err().code,ErrorCode::CandidateRejected);
        let grid = Grid::supports(&mut g,&f,&qs,3,&ledger).unwrap();
        grid.check_supports(&mut g,&f,&qs,3).unwrap();
        assert_eq!(grid.check_supports(&mut g,&f,&qs,4).unwrap_err().code,ErrorCode::CandidateRejected);
        let mut wrong = qs;
        wrong[0] = circle([0,0],[7,8],4);
        assert_eq!(grid.check_supports(&mut g,&f,&wrong,3).unwrap_err().code,ErrorCode::CandidateRejected);
        let check = |kinds:&[u32],words:&[u32]| -> Result<()> {
            let audit = disk_audit::Audit::new(&index,qs.len(),words,&ledger,CANCEL)?;
            stroke_check::check(&g,&f,&grid,&qs,table,kinds,&ledger,Some(audit))
        };
        let kinds = [5,4,3,1];
        let hits = [0,0,2,4,4, 0,0,1,0, 0,1,1,1];
        check(&kinds,&hits).unwrap();
        assert_eq!(check(&[5,3,3,1],&hits).unwrap_err().code,ErrorCode::CandidateRejected);
        for (i,v) in [(1,1),(2,1),(5,1),(6,1),(10,0)] {
            let mut bad = hits;
            bad[i] = v;
            assert_eq!(check(&kinds,&bad).unwrap_err().code,ErrorCode::CandidateRejected);
        }
        let verify = |words:&[u32]| stroke_gaps::verify(&g,&f,&grid,&qs,&kinds,words,3,&ledger);
        let gaps = [1,3,1,0,1,0,2,2];
        verify(&gaps).unwrap();
        for (i,v) in [(1,2),(3,1),(5,1),(6,1),(7,1)] {
            let mut bad = gaps;
            bad[i] = v;
            assert_eq!(verify(&bad).unwrap_err().code,ErrorCode::CandidateRejected);
        }
    }
    ledger.seal().unwrap();
}

#[test]
fn complete_mixed_report_respects_the_exact_peak_and_rolls_back_last_cancellation() {
    let area = target();
    let index = super::super::published_region_connectivity(Input::Algebraic(&area),CANCEL,0).unwrap();
    let qs = batch();
    for (name,query) in [("分类",Query::Placement),("追溯",Query::Trace),("间距",Query::Gaps(u32::MAX))] {
        let state = CancellationState::new();
        let token = state.token();
        let budget = |limit| strokes::budget(&index,&qs,token,0,limit,query).unwrap();
        let full = budget(WORKING_SET_LIMIT);
        let out = strokes::execute(&index,&qs,token,&full,query,|| {}).unwrap();
        use RoundSegmentPlacement::*;
        for (i,k) in [Disjoint,Touches,Straddles,StrictlyInside].into_iter().enumerate() {
            assert_eq!(out.0.get(i),Some(k));
        }
        assert_eq!(out.1.is_some(),!matches!(query,Query::Placement));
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
        std::println!("异宽点线弧与整圆{name}受控峰值 {peak} 字节");
    }
}
