use super::*;
use cosmos_pointset_checker::RawPoint32;

fn point(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

#[test]
fn inset_budget_covers_exact_scratch_and_final_cancellation() {
    let source = [point(0,0),point(20,0),point(20,20),point(0,20)];
    let entry = controls().unwrap() + size_of_val(&source) as u64 + size_of::<CancellationState>() as u64;
    // 容纳四个源槽和各一条上下线，下一笔固定根式幅值区必须在同账被拒绝。
    let limit = entry + (6 * size_of::<Line>()) as u64;
    let error = run(&source, 1, CancellationToken::empty(), 0, limit, || panic!("预算失败不进入终裁"))
        .err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);

    let state = CancellationState::new();
    let error = run(&source, 1, state.token(), 0, WORKING_SET_LIMIT, || state.request_cancel())
        .err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert!(matches!(publish_convex_inset(&source, 1, CancellationToken::empty(), 0).unwrap(), PublishedConvexInset::Area(_)));
}

#[test]
fn inset_checker_rejects_false_empty_and_wrong_frozen_active_lines() {
    let source = [Line::from_points([0,0],[20,0],0).unwrap(), Line::from_points([20,0],[20,20],1).unwrap(),
        Line::from_points([20,20],[0,20],2).unwrap(), Line::from_points([0,20],[0,0],3).unwrap()];
    let lo = [source[0]];
    let hi = [source[2]];
    let strip = [Line::vertical(0,false),Line::vertical(20,true)];
    let c = Certificate { source: &source, lower: &lo, upper: &hi, strip, r: 1 };
    let ledger = ResourceLedger::new(0, 8192, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let mut exact = Exact::new(&ledger, CancellationToken::empty()).unwrap();
    let wrong = cosmos_region_boundary::inset::Projection::Empty { maximum: Some(Cut::Vertical(strip[0])) };
    assert_eq!(c.verify(wrong,&mut exact).err().unwrap().code, ErrorCode::CandidateRejected);
    let candidate = project(&lo,&hi,strip,1,&mut exact).unwrap();
    let (start,end,area) = c.verify(candidate,&mut exact).unwrap().unwrap();
    assert!(area);
    let mut words = [0u64;12];
    for (row, line) in words.chunks_exact_mut(3).zip(source) {
        row.copy_from_slice(&line.parts().map(|n| n as u64));
    }
    c.verify_words(&words,start,end,&mut exact).unwrap();
    words[2] = 2; // 保持轮廓为凸四边形，但实际支已脱离原半平面。
    assert_eq!(c.verify_words(&words,start,end,&mut exact).unwrap_err().code, ErrorCode::CandidateRejected);
    drop(exact);
    ledger.seal().unwrap();
}
