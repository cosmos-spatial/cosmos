use super::*;
use crate::{publish_round_union,segment_profile::{ClearanceSupport,RoundSupport}};
use crate::algebraic::general::metric::{stroke::StrokeTest,stroke_check::StrokeCheck};
use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_pointset_checker::RawPoint32;
use cosmos_runtime::LedgerState;

const CANCEL:CancellationToken<'static> = CancellationToken::empty();

fn p([x,y]:[i32;2]) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }
fn slot(a:[i32;2],b:[i32;2],diameter_nm:u32) -> RoundSegment {
    RoundSegment { center:[p(a),p(b)],diameter_nm }
}
fn target() -> PublishedAlgebraicRegion {
    let pad = RoundSupport { support:ClearanceSupport::Point(p([0,0])),diameter_nm:10 };
    publish_round_union(&[pad],CANCEL,0).unwrap()
}

#[test]
fn state_is_local_to_each_pair_and_both_directions_match_on_each_closed_quadrant() {
    let (area,empty) = (target(),PublishedAlgebraicRegion::empty());
    let inputs = [Input::Algebraic(&area),Input::Algebraic(&empty)];
    let index = super::super::published_region_connectivity(inputs[0],CANCEL,0).unwrap();
    let probes = [
        slot([-10,2],[10,2],1),slot([20,30],[20,30],1),
        slot([-2,14],[14,2],10),slot([-2,14],[14,2],9),slot([-2,14],[14,2],11),
        slot([3,4],[3,4],1),slot([-4,-9],[4,-9],8),slot([-5,-2],[-5,4],1),
        slot([6,-8],[8,-10],10),slot([0,3],[0,4],2),slot([-3,-4],[3,4],1),
    ];
    let ledger = strokes::budget(&index,&probes,CANCEL,0,WORKING_SET_LIMIT,Query::Trace).unwrap();
    {
        let mut g = Geometry::new(&ledger,CANCEL).unwrap();
        let (f,split) = source::stage(&mut g,inputs,&ledger).unwrap();
        source::verify(&mut g,&f,split,inputs).unwrap();
        axes::check_support(&mut g,&f).unwrap();
        assert_eq!(f.pieces.len(),4);
        let mut build = StrokeTest::new(&ledger,CANCEL).unwrap();
        let mut audit = StrokeCheck::new(&ledger,CANCEL).unwrap();
        let mut seen = [false;3];
        for i in 0..f.pieces.len() {
            for &s in &probes {
                let mut reversed = s;
                reversed.center.reverse();
                let cmp = build.compare(&g,&f,i,s).unwrap();
                assert_eq!(cmp,audit.check(&g,&f,i,s).unwrap(),"{i} {s:?}");
                assert_eq!(cmp,audit.check(&g,&f,i,reversed).unwrap());
                assert_eq!(cmp,build.compare(&g,&f,i,reversed).unwrap());
                seen[match cmp { Ordering::Less=>0, Ordering::Equal=>1, Ordering::Greater=>2 }] = true;
            }
        }
        assert_eq!(seen,[true;3]);
    }
    ledger.seal().unwrap();
}

#[test]
fn wrong_order_envelope_placement_and_boundary_assignment_are_rejected() {
    let (area,empty) = (target(),PublishedAlgebraicRegion::empty());
    let inputs = [Input::Algebraic(&area),Input::Algebraic(&empty)];
    let index = super::super::published_region_connectivity(inputs[0],CANCEL,0).unwrap();
    let rows = [slot([-10,0],[10,0],1),slot([-4,9],[4,9],8),slot([0,0],[1,0],1)];
    let ledger = strokes::budget(&index,&rows,CANCEL,0,WORKING_SET_LIMIT,Query::Trace).unwrap();
    {
        let mut g = Geometry::new(&ledger,CANCEL).unwrap();
        let (f,split) = source::stage(&mut g,inputs,&ledger).unwrap();
        source::verify(&mut g,&f,split,inputs).unwrap();
        axes::check_support(&mut g,&f).unwrap();
        let mut points = rows.map(|s| s.center);
        stroke_check::bind(points.as_flattened(),&rows,CANCEL).unwrap();
        points[0].reverse();
        assert_eq!(stroke_check::bind(points.as_flattened(),&rows,CANCEL).unwrap_err().code,ErrorCode::CandidateRejected);
        points[0].reverse();
        let grid = Grid::strokes(&mut g,&f,&rows,&ledger).unwrap();
        grid.check_strokes(&mut g,&f,&rows).unwrap();
        let mut other = rows;
        other[1].center[1] = p([5,9]);
        assert_eq!(grid.check_strokes(&mut g,&f,&other).unwrap_err().code,ErrorCode::CandidateRejected);
        let frozen = prepare_centers(&mut g,&f,&index,points.as_flattened(),&ledger).unwrap();
        let table = Table::read(6,frozen.as_slice()).unwrap();
        let north = prepare_centers(&mut g,&f,&index,&[p([0,5])],&ledger).unwrap();
        let Some(Location::Boundary { pieces,.. }) = Table::read(1,north.as_slice()).unwrap().get(0)
            else { panic!("北极应在边界") };
        let top = pieces[0];
        let test = |kind:&[u32],words:&[u32]| -> Result<()> {
            let audit = disk_audit::Audit::new(&index,rows.len(),words,&ledger,CANCEL)?;
            stroke_check::check(&g,&f,&grid,&rows,table,kind,&ledger,Some(audit))
        };
        let good = [0,2,3,3,0,1,1,1,top,0];
        test(&[3,4,1],&good).unwrap();
        for bad in [[4,4,1],[3,3,1],[3,4,2],[3,4,5],[3,4,0]] {
            assert_eq!(test(&bad,&good).unwrap_err().code,ErrorCode::CandidateRejected);
        }
        for (i,v) in [(1,1),(5,0),(8,1-top),(9,1)] {
            let mut bad = good;
            bad[i] = v;
            assert_eq!(test(&[3,4,1],&bad).unwrap_err().code,ErrorCode::CandidateRejected);
        }
    }
    ledger.seal().unwrap();
}

#[test]
fn complete_segment_report_respects_the_exact_peak_and_rolls_back_last_cancellation() {
    let area = target();
    let index = super::super::published_region_connectivity(Input::Algebraic(&area),CANCEL,0).unwrap();
    let qs = [slot([-2,14],[14,2],10),slot([-10,2],[10,2],1),slot([0,0],[1,0],8)];
    for traced in [false,true] {
        let query = if traced { Query::Trace } else { Query::Placement };
        let state = CancellationState::new();
        let token = state.token();
        let budget = |limit| strokes::budget(&index,&qs,token,0,limit,query).unwrap();
        let full = budget(WORKING_SET_LIMIT);
        let out = strokes::execute(&index,&qs,token,&full,query,|| {}).unwrap();
        assert_eq!(out.0.get(0),Some(RoundSegmentPlacement::Touches));
        assert_eq!(out.0.get(1),Some(RoundSegmentPlacement::Straddles));
        assert_eq!(out.0.get(2),Some(RoundSegmentPlacement::CoveredWithContact));
        assert_eq!(out.1.is_some(),traced);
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
        std::println!("圆端直段 traced={traced} 受控峰值 {peak} 字节");
    }
}
