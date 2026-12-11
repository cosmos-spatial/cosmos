use super::*;
use crate::region_boolean::frontier::tests::separate_triangles;
use cosmos_foundation::CancellationState;
use cosmos_runtime::LedgerState;

#[test]
fn selected_triangle_only_uses_its_three_edges_and_final_cancel_reclaims_it() {
    let network = separate_triangles();
    let token = CancellationToken::empty();
    let halves = network.face_boundary(1, token).unwrap();
    let other = network.face_boundary(2, token).unwrap();
    assert_eq!((network.support().edge_count(), halves.len(), other.len()), (6, 3, 3));
    for &half in halves {
        let edge = network.half_edge(half as usize).unwrap();
        assert_eq!((edge.left_face, edge.right_face), (1, 0));
        assert!(!other.contains(&half));
    }
    let borrowed = network.borrowed_bytes().unwrap();
    let fixed = operation_control(0).unwrap();
    let account = |limit| ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
    let success = account(WORKING_SET_LIMIT);
    let result = network.run_face(1, &success, token, || {}).unwrap();
    let completed = success.snapshot();
    assert_eq!((completed.state, result.edge_count()), (LedgerState::ClosedWithResult, 3));
    let direct = network.face_region(1, token, 0).unwrap();
    assert_eq!(direct.edge_count(), 3);
    let tight = account(completed.high_water - 1);
    let error = network.run_face(1, &tight, token, || panic!("超额后不得进入移交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);

    let state = CancellationState::new();
    let cancelled = account(WORKING_SET_LIMIT);
    let error = network.run_face(1, &cancelled, state.token(), || {
        let before = cancelled.snapshot();
        assert_eq!((before.state, before.used, before.pending), (LedgerState::Open, completed.used, 0));
        state.request_cancel();
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    for ledger in [&tight, &cancelled] {
        let end = ledger.snapshot();
        assert_eq!((end.state, end.used, end.pending), (LedgerState::Sealed, fixed, 0));
    }
    assert_eq!(network.face_region(0, token, 0).err().unwrap().code, ErrorCode::ContractMismatch);
    assert_eq!(network.face_region(3, token, 0).err().unwrap().code, ErrorCode::ResultIndexOutOfRange);
    assert_eq!(network.face_region(0, state.token(), 0).err().unwrap().code, ErrorCode::Cancelled);
    drop(network);
    assert_eq!(direct.edge_count(), 3);
    println!("选定三边、全网六边，单面内部受控峰值 {} B，独立冻结结果 {} B",
        completed.high_water, completed.used - fixed);
}
