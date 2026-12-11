extern crate std;

use super::*;
use cosmos_foundation::CancellationState;
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_runtime::LedgerState;
use cosmos_triangulation::{incircle, orientation};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

#[test]
fn determinant_extreme_and_ordered_collinearity_are_exact() {
    let m = 1_000_000_000;
    assert_eq!(orientation(p(-m,-m),p(m,m-1),p(m-1,m-2)), -1);
    assert_eq!(incircle(p(0,0),p(1,0),p(2,0),p(0,1)), 2);
    assert_eq!(incircle(p(-m,-m),p(m,-m),p(m,m),p(-m,m)), 0);
    assert!(incircle(p(-m,-m),p(m,-m),p(m,m),p(-m,m-1)) > 0);
}

#[test]
fn budget_minus_one_and_final_cancellation_release_both_paths() {
    let outer = [p(0,0),p(20,0),p(20,20),p(0,20)];
    let hole = [p(6,6),p(14,6),p(14,14),p(6,14)];
    let holes = [&hole[..]];
    let cdt = CdtInput { outer:&outer, holes:&holes };
    let points = [RawPoint32::new(0,0),RawPoint32::new(20,0),RawPoint32::new(20,20),RawPoint32::new(0,20)];
    let cloud = cosmos_pointset::create_point_set_i32(&points).unwrap();
    let fixed = control(0).unwrap();
    let token = CancellationToken::empty();
    for (name, borrowed, with_hole) in [("普通网",cloud.borrowed_bytes().unwrap(),false),("约束网",cdt.borrowed_bytes(8).unwrap(),true)] {
        let open = |limit| ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
        let entry = open(LIMIT);
        let run = |ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: fn()| {
            if with_hole { run_cdt(cdt, 8, ledger, cancel, before_commit) }
            else { run_delaunay(&cloud, ledger, cancel, before_commit) }
        };
        let _mesh = run(&entry, token, || {}).unwrap();
        let peak = entry.snapshot();
        assert_eq!(peak.state, LedgerState::ClosedWithResult);
        let tight = open(peak.high_water - 1);
        assert_eq!(run(&tight, token, || panic!("预算拒绝不能递交")).err().unwrap().code,ErrorCode::BudgetExceeded);
        let cancelled = open(LIMIT);
        let state = CancellationState::new();
        let before_commit = || {
            let before = cancelled.snapshot();
            assert_eq!((before.state,before.used,before.pending),(LedgerState::Open,peak.used,0));
            state.request_cancel();
        };
        let got = if with_hole { run_cdt(cdt,8,&cancelled,state.token(),before_commit) }
            else { run_delaunay(&cloud,&cancelled,state.token(),before_commit) };
        let error = got.err().unwrap();
        assert_eq!((error.code, error.stage, error.input_index), (ErrorCode::Cancelled, Some(ErrorStage::Commit), None), "{name}");
        for ledger in [&tight,&cancelled] {
            let end = ledger.snapshot();
            assert_eq!((end.state,end.used,end.pending),(LedgerState::Sealed, fixed, 0));
        }
        std::println!("{name} 检查用峰值 {} B，发布载荷与控制块 {} B，预算少 1 B 和最后取消均退至固定费用",
            peak.high_water, peak.used - fixed);
    }
}

#[test]
fn cancellation_preserves_actual_admission_construction_and_validation_stages() {
    let raw = [RawPoint32::new(0,0), RawPoint32::new(5,0), RawPoint32::new(1,3)];
    let input = cosmos_pointset::create_point_set_i32(&raw).unwrap();
    let before = CancellationToken::empty();
    let ledger = admit(|| input.borrowed_bytes(), 0, before).unwrap();
    let candidate = cosmos_triangulation::delaunay(&ledger, &input, before).unwrap();
    let state = CancellationState::new();
    state.request_cancel();
    let cancelled = state.token();
    for (error, stage) in [
        (admit(|| panic!("取消后不得计算借用字节"), 0, cancelled).err().unwrap(), ErrorStage::ResourceAdmission),
        (prepare_delaunay(&input, &ledger, cancelled).err().unwrap(), ErrorStage::CandidateConstruction),
        (validate_delaunay(&candidate, &input, &ledger, cancelled).err().unwrap(), ErrorStage::CandidateValidation),
    ] {
        assert_eq!((error.code, error.stage, error.input_index), (ErrorCode::Cancelled, Some(stage), None));
    }

    let annotate = cancel_at(ErrorStage::CandidateValidation);
    let precise = Error { code: ErrorCode::Cancelled, stage: Some(ErrorStage::CandidateConstruction), input_index: None };
    assert_eq!(annotate(precise), precise);
    let other = Error { code: ErrorCode::CandidateRejected, stage: None, input_index: Some(2) };
    assert_eq!(annotate(other), other);
}

#[test]
fn actual_constraints_cannot_be_relabelled_or_removed_from_circle_check() {
    let outer = [p(0,0),p(20,0),p(20,20),p(7,20),p(7,7),p(6,6),p(7,5),p(7,3),p(4,3),p(4,20),p(0,20)];
    let a = [p(3,6),p(2,7),p(2,5)];
    let b = [p(15,3),p(18,4),p(16,6)];
    let holes = [&a[..],&b[..]];
    let input = CdtInput { outer:&outer,holes:&holes };
    let count = 17;
    let token = CancellationToken::empty();
    let ledger = ResourceLedger::new(input.borrowed_bytes(count).unwrap(),control(0).unwrap(),LIMIT,LIMIT).unwrap();
    let mut mesh = cosmos_triangulation::cdt(&ledger,input,count,token).unwrap();
    exact::verify(&mesh,MeshDimension::Area,&ledger,token).unwrap();
    sources::verify(&mesh,input,count,&ledger,token).unwrap();
    let edges = mesh.edges.as_mut_slice();
    let a = edges.iter().position(|edge| edge.source == 11).unwrap();
    let b = edges.iter().position(|edge| edge.source == 14).unwrap();
    edges[a].source = 14;
    edges[b].source = 11;
    exact::verify(&mesh,MeshDimension::Area,&ledger,token).unwrap();
    assert_eq!(sources::verify(&mesh,input,count,&ledger,token).err().unwrap().code,ErrorCode::CandidateRejected);
    let edges = mesh.edges.as_mut_slice();
    edges[a].source = 11;
    edges[b].source = 14;
    let points = mesh.points.as_slice();
    let ts = mesh.triangles.as_slice();
    let e = edges.iter_mut().find(|edge| {
        if edge.source == NONE || edge.faces.contains(&NONE) { return false; }
        let others = edge.faces.map(|f| ts[f as usize].vertices.into_iter().find(|v| !edge.vertices.contains(v)).unwrap());
        let [a,b,c,d] = [edge.vertices[0],edge.vertices[1],others[0],others[1]].map(|p| points[p as usize]);
        incircle(a,b,c,d) > 0
    }).expect("已核原约束确实横穿普通 Delaunay 的一条必需边");
    e.source = NONE;
    e.material_left = false;
    assert_eq!(exact::verify(&mesh,MeshDimension::Area,&ledger,token).err().unwrap().code,ErrorCode::CandidateRejected);
}
