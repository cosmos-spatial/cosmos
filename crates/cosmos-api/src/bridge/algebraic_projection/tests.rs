//! 用同一输入的计算峰值核对剩余额度，绑定非空取消状态。
use super::*;
use crate::{CancellationState, ClearanceSupport, ErrorCode, Point, RawPoint32, RoundSupport, union_round_supports};

const LIMIT: u64 = 16 * 1024 * 1024 * 1024;

fn pads(x: i32) -> AlgebraicRegion {
    let p = Point::try_from_i32(RawPoint32::new(x, 1)).unwrap();
    union_round_supports(&[RoundSupport { support: ClearanceSupport::Point(p), diameter_nm: 4 }]).unwrap()
}

fn check_edge<T>(peak: u64, cancel: CancellationToken<'_>, run: impl Fn(u64) -> Result<T>) {
    let state = cancel.borrowed_state_bytes() as u64;
    assert!(state > 0);
    let room = LIMIT - peak - CONTROL as u64 + state;
    drop(run(room).unwrap());
    let error = run(room + 1).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
}

#[test]
fn outer_control_and_cancel_state_move_once_across_projection_and_length() {
    let source = pads(5);
    let stop = CancellationState::new();
    let token = stop.token();
    let frame = LineProjectionFrame::from_integers([0, 0], [2, 0]);
    let (image, cost) = region::project_published_algebraic_region(&source.0, frame, token, 0).unwrap();
    check_edge(cost.peak_controlled_bytes, token, |n| project(&source, frame, n, token));
    let back = LineProjectionFrame::from_integers([3, 0], [-1, 0]);
    let (_, cost) = image.reframe_with_cost(back, token).unwrap();
    check_edge(cost.peak_controlled_bytes, token, |n| reframe(&image, back, n, token));
    let (_, cost) = image.measure_length_with_cost(8, token).unwrap();
    check_edge(cost.peak_controlled_bytes, token, |n| measure(&image, 8, n, token));
}

#[test]
fn same_and_distinct_owners_hold_the_budget_edge_for_same_frame_queries() {
    let frame = LineProjectionFrame::from_integers([0, 0], [1, 0]);
    let left = pads(1).project_onto_line(frame).unwrap();
    let other = pads(9).project_onto_line(frame).unwrap();
    let stop = CancellationState::new();
    let token = stop.token();
    for right in [&left, &other] {
        let (_, cost) = left.unite_with_cost(right, token).unwrap();
        check_edge(cost.peak_controlled_bytes, token, |n| unite(&left, right, n, token));
        let (_, cost) = left.intersect_with_cost(right, token).unwrap();
        check_edge(cost.peak_controlled_bytes, token, |n| intersect(&left, right, n, token));
        let (_, cost) = left.compare_gap_nm_with_cost(right, 4, token).unwrap();
        check_edge(cost.peak_controlled_bytes, token, |n| compare_gap(&left, right, 4, n, token));
        let (_, cost) = left.closest_span_with_cost(right, token).unwrap();
        check_edge(cost.peak_controlled_bytes, token, |n| closest_span(&left, right, n, token));
        let a = left.interval(0).unwrap().start;
        let b = right.interval(0).unwrap().end;
        assert_eq!(compare(a,b,LIMIT,token).unwrap_err().code, ErrorCode::BudgetExceeded);
        assert_eq!(compare_integer(b,0,LIMIT,token).unwrap_err().code, ErrorCode::BudgetExceeded);
        assert_eq!(compare(a,b,0,token).unwrap_err().code, ErrorCode::InternalInvariantViolation);
        assert_eq!(compare(a,b,u64::MAX,token).unwrap_err().code, ErrorCode::RepresentationCapacityExceeded);
    }
}

#[test]
fn converting_an_ordinary_projection_counts_the_cancel_state_and_owner_once() {
    let frame = LineProjectionFrame::from_integers([0,1],[1,1]);
    let source = crate::Region::rectangle([0,0],[7,2]).unwrap().project_onto_line(frame).unwrap();
    let state = CancellationState::new();
    let token = state.token();
    let (_,cost) = source.to_algebraic_with_cost(token).unwrap();
    check_edge(cost.peak_controlled_bytes,token,|n| from_ordinary(&source,n,token));
}

#[test]
fn section_transfers_each_material_and_the_cancel_state_once() {
    let stop = CancellationState::new();
    let token = stop.token();
    let frame = LineProjectionFrame::from_integers([0,1],[1,0]);
    let ordinary = crate::Region::rectangle([1,0],[8,3]).unwrap();
    let raised = pads(3);
    for material in [crate::RegionRef::from(&ordinary),crate::RegionRef::from(&raised)] {
        let (_,cost) = crate::line_projection::section(material,frame,0,token).unwrap();
        check_edge(cost.peak_controlled_bytes + SECTION_CONTROL as u64,token,|outer| {
            section(material,frame,outer,token)
        });
    }
}
