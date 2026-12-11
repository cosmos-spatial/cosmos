use super::*;
use cosmos_foundation::ErrorCode;
use cosmos_pointset_checker::{Point, RawPoint32};
use crate::algebraic::DiskOffsetAdmission;

fn square(radius: u32) -> PublishedAlgebraicRegion {
    let points = [[0, 0], [20, 0], [20, 20], [0, 20]].map(|[x, y]| Point::try_from_i32(RawPoint32::new(x, y)).unwrap());
    let admission = DiskOffsetAdmission::new(&points, radius, CancellationToken::empty(), 0).unwrap();
    let mut candidate = admission.candidate(points.len()).unwrap();
    for p in points { candidate.append(p).unwrap(); }
    candidate.verify_and_publish().unwrap()
}

#[test]
fn algebraic_conversion_counts_live_adapter_against_arrangement_budget() {
    let region = square(5);
    let count = region.piece_count();
    let total = controls().unwrap() + region.borrowed_bytes().unwrap() + size_of::<CancellationState>() as u64;
    let adapter = size_of::<Words>() + size_of::<Rationals<'_>>() + size_of::<Points<'_, '_>>()
        + size_of::<PrimitiveFragment<'_, '_, '_>>();
    // 四组转接完整容纳，第一次排列支取仍必须在同一上限内拒绝。
    let limit = total + (adapter * count) as u64;
    let error = region.convert(CancellationToken::empty(), 0, limit, || panic!("未签发结果"))
        .err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    assert!(region.to_region(CancellationToken::empty(), 0).unwrap().is_some());
}

#[test]
fn algebraic_conversion_final_cancel_releases_prepared_region() {
    let region = square(5);
    let state = CancellationState::new();
    let error = region.convert(state.token(), 0, WORKING_SET_LIMIT, || state.request_cancel())
        .err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    assert!(region.to_region(CancellationToken::empty(), 0).unwrap().is_some());
}

#[test]
fn algebraic_conversion_checks_the_actual_arc_branch_and_ends() {
    let region = square(5);
    let source = region.piece(1).unwrap();
    let words = scalars(source).unwrap().map(|scalar| RationalWords::encode(scalar).unwrap());
    let [h, k, radius_squared, x, y, u, v] = words.each_ref()
        .map(|word| word.view(CancellationToken::empty()).unwrap());
    let [x, y, u, v] = [&x, &y, &u, &v].map(QuadraticRef::rational);
    let ends = [PointInput { x: &x, y: &y }, PointInput { x: &u, y: &v }];
    let arc = |direction, endpoints| PrimitiveFragment::Arc {
        circle: RationalCircleInput { h: &h, k: &k, radius_squared: &radius_squared },
        endpoints, direction,
    };
    verify_fragment(arc(ArcDirection::Counterclockwise, ends), source).unwrap();
    assert_eq!(verify_fragment(arc(ArcDirection::Clockwise, ends), source).unwrap_err().code,
        ErrorCode::CandidateRejected);
    assert_eq!(verify_fragment(arc(ArcDirection::Counterclockwise, [ends[1], ends[0]]), source).unwrap_err().code,
        ErrorCode::CandidateRejected);
}
