use super::*;
use super::super::super::tests::nested;
use cosmos_foundation::CancellationState;
use cosmos_pointset_checker::RawPoint32;
use cosmos_runtime::LedgerState;

fn p(x: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,0)).unwrap() }

#[test]
fn valid_local_ids_and_an_independently_valid_operation_cannot_replace_the_actual_seeds() {
    let material = nested();
    let token = CancellationToken::empty();
    let input = Input::Algebraic(&material);
    let index = published_region_connectivity(input, token, 0).unwrap();
    let points = [p(9), p(3)];
    let rows = index.locate_batch(&points, token, 0).unwrap();
    let hole = |i| match rows.get(i).unwrap() {
        Hit::Complement { complement } if complement != 0 => complement,
        _ => panic!(),
    };
    let (x,y) = (hole(0),hole(1));
    assert_ne!(x,y);
    let request = Seeds::FillHoles(&points);
    verify_request(request, &rows, Pick::FillHoles(&[x,y]), token).unwrap();
    for wrong in [
        Pick::FillHoles(&[y,x]), Pick::FillHoles(&[x,x]), Pick::FillHoles(&[x]),
        Pick::Holes(&[x,y]), Pick::FillAllHoles,
    ] {
        assert_eq!(verify_request(request,&rows,wrong,token).unwrap_err().code, ErrorCode::CandidateRejected);
    }
    let none = index.locate_batch(&[], token, 0).unwrap();
    assert_eq!(verify_request(Seeds::Holes(&[]), &none, Pick::FillHoles(&[]), token).unwrap_err().code,
        ErrorCode::CandidateRejected);
}

#[test]
fn retained_point_rows_and_local_ids_share_the_selection_budget_until_handover() {
    let material = nested();
    let state = CancellationState::new();
    let token = state.token();
    let input = Input::Algebraic(&material);
    let index = published_region_connectivity(input, token, 0).unwrap();
    let points = [p(3),p(3)];
    let request = Seeds::FillHoles(&points);
    let rows = index.locate_batch(&points, token, 0).unwrap();
    let account = |limit| budget_at(&index, request, &rows, token, control(), limit).unwrap();
    let full = account(WORKING_SET_LIMIT);
    let expected = material.borrowed_bytes().unwrap() + index.words.as_ref().unwrap().allocation_bytes()
        + rows.allocation_bytes() + (size_of_val(&index) + size_of_val(&points) + size_of_val(&rows)
        + token.borrowed_state_bytes()) as u64;
    assert_eq!(full.snapshot().borrowed, expected);
    let pending = prepare_at(&index, request, &rows, token, &full);
    let area = finish(pending, token, &full, || {}).unwrap();
    assert!(area.piece_count() != 0);
    assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
    let peak = full.snapshot().high_water;
    let low = account(peak-1);
    let attempt = prepare_at(&index, request, &rows, token, &low);
    let err = finish(attempt, token, &low, || panic!("不足额不得提交")).err().unwrap();
    assert_eq!(err.code, ErrorCode::BudgetExceeded);
    let stop = account(peak);
    let attempt = prepare_at(&index, request, &rows, token, &stop);
    let err = finish(attempt, token, &stop, || state.request_cancel()).err().unwrap();
    assert_eq!((err.code,err.stage), (ErrorCode::Cancelled,Some(ErrorStage::Commit)));
    assert_eq!(stop.snapshot().high_water, peak);
    for s in [low.snapshot(), stop.snapshot()] {
        assert_eq!((s.state,s.used,s.pending), (LedgerState::Sealed,s.exit,0));
    }
    std::println!("按点定向填孔选面阶段受控峰值 {peak} 字节");
}
