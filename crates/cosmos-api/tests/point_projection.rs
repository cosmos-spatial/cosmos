#![forbid(unsafe_code)]
use cosmos_api::{IntegerSign, LineProjectionFrame as Frame, Point, ProjectionRational as R, RawPoint32};

fn point(x: i32, y: i32) -> Point {
    Point::try_from_i32(RawPoint32::new(x, y)).unwrap()
}

#[test]
fn single_point_uses_the_actual_anchor_and_non_unit_rational_direction() {
    let value = {
        let f = Frame::from_limbs(
            [R { sign: IntegerSign::Positive, numerator: &[1], denominator: &[2] },
             R { sign: IntegerSign::Negative, numerator: &[2], denominator: &[3] }],
            [R { sign: IntegerSign::Positive, numerator: &[2], denominator: &[3] },
             R { sign: IntegerSign::Negative, numerator: &[1], denominator: &[5] }],
        );
        f.project_point(point(-7, 4)).expect("单点的精确直线投影")
    };
    // 内积为 −89/15，方向的平方范数为 109/225。
    assert_eq!(value.interval_count(), 1);
    let row = value.interval(0).unwrap();
    assert!(row.is_point);
    for end in [row.start, row.end] {
        assert!(end.radical().is_none());
        assert!(matches!(end.center().sign(), IntegerSign::Negative));
        assert_eq!(end.center().numerator_limbs(), [1335]);
        assert_eq!(end.center().denominator_limbs(), [109]);
    }
}

use cosmos_api::{CancellationState, CancellationToken, ErrorCode, ErrorStage};

#[test]
fn endpoints_of_p0_and_zero_use_their_true_sign_without_borrowing_a_set() {
    let axis = Frame::from_integers([0, 0], [1, -1]);
    let limit = 1_000_000_000;
    let state = CancellationState::new();
    for token in [CancellationToken::empty(), state.token()] {
        for i in [-limit, 0, limit] {
            let (proj, cost) = axis.project_point_with_cost(point(i, -i), token).unwrap();
            assert_eq!(cost.projected_edge_count, 0);
            assert_eq!(cost.borrowed_bytes, token.borrowed_state_bytes() as u64);
            let item = proj.interval(0).unwrap();
            assert!(item.is_point);
            for v in [item.start, item.end] {
                assert!(v.radical().is_none());
                let value = v.center();
                let n = match (value.sign(), value.numerator_limbs()) {
                    (IntegerSign::Zero, []) => 0,
                    (IntegerSign::Positive, [a]) => i32::try_from(*a).unwrap(),
                    (IntegerSign::Negative, [a]) => -i32::try_from(*a).unwrap(),
                    _ => panic!("整数端点应规范编码"),
                };
                assert_eq!(value.denominator_limbs(), [1]);
                assert_eq!(n, i);
            }
        }
    }
}

#[test]
fn cancellation_precedes_a_zero_direction() {
    let frame = Frame::from_integers([0, 0], [0, 0]);
    let p = point(0, 0);
    let invalid = frame.project_point(p).err().unwrap();
    assert_eq!((invalid.code, invalid.stage), (ErrorCode::ContractMismatch, Some(ErrorStage::InputValidation)));
    let stop = CancellationState::new();
    stop.request_cancel();
    let cancelled = frame.project_point_with_cancel(p, stop.token()).err().unwrap();
    assert_eq!((cancelled.code, cancelled.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}
