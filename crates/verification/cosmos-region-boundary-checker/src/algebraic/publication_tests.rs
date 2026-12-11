use super::*;
use cosmos_pointset_checker::RawPoint32;

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

#[test]
fn algebraic_signature_binds_original_boundary_not_just_convexity() {
    let good = [p(0, 0), p(2, 0), p(2, 2), p(0, 2)];
    let admission = DiskOffsetAdmission::new(&good, 2, CancellationToken::empty(), 0).unwrap();
    let mut candidate = admission.candidate(3).unwrap();
    for point in [good[0], good[1], good[3]] { candidate.append(point).unwrap(); }
    assert_eq!(candidate.verify_and_publish().err().unwrap().code, ErrorCode::CandidateRejected);
    admission.seal_failure().unwrap();

    // 模拟写入器给横坐标引入偏移。候选仍是同样的凸四边形，但与原输入错绑。
    let admission = DiskOffsetAdmission::new(&good, 2, CancellationToken::empty(), 0).unwrap();
    let mut candidate = admission.candidate(good.len()).unwrap();
    for point in good {
        let biased = (u64::from((point.x() + 7) as u32) << 32) | u64::from(point.y() as u32);
        candidate.words.loan().append(biased).unwrap();
    }
    assert_eq!(candidate.verify_and_publish().err().unwrap().code, ErrorCode::CandidateRejected);
    admission.seal_failure().unwrap();

    // 局部全正转的星形，候选载荷逐词照录原序也不能签发。
    let star = [p(-3, 1), p(2, -3), p(0, 3), p(-2, -3), p(3, 1)];
    let admission = DiskOffsetAdmission::new(&star, 1, CancellationToken::empty(), 0).unwrap();
    let mut candidate = admission.candidate(star.len()).unwrap();
    for point in star { candidate.append(point).unwrap(); }
    assert_eq!(candidate.verify_and_publish().err().unwrap().code, ErrorCode::CandidateRejected);
    admission.seal_failure().unwrap();
}

#[test]
fn algebraic_publication_budget_rejects_before_payload() {
    let source = [p(0, 0), p(2, 0), p(0, 2)];
    let limit = fixed_control().unwrap() + size_of_val(&source) as u64 + size_of::<CancellationState>() as u64
        + BufferLayout::<u64>::for_capacity(3).unwrap().allocation_bytes()
        + SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes() - 1;
    let admission = DiskOffsetAdmission::with_limit(&source, Some(1), CancellationToken::empty(), 0, limit).unwrap();
    let before = admission.ledger.snapshot();
    assert_eq!(admission.candidate(3).err().unwrap().code, ErrorCode::BudgetExceeded);
    assert_eq!(admission.ledger.snapshot(), before);
    admission.seal_failure().unwrap();
}
