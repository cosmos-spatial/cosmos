#[allow(dead_code)]
mod overlap_support;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::*;
use overlap_support::{
    circle, line,
    segment::{common::Input, q, r},
    with_points,
};
const CCW: ArcDirection = ArcDirection::Counterclockwise;

#[test]
fn circle_rejects_illegal_domain_carrier_endpoints_and_degeneracy_before_empty_success() {
    let valid = [
        r(1, 1),
        r(0, 1),
        r(0, 1),
        r(1, 1),
        r(-1, 1),
        r(0, 1),
        r(0, 1),
        r(-1, 1),
    ];
    for (rho, specs) in [
        (0, valid),
        (-1, valid),
        (1, {
            let mut p = valid;
            p[6] = r(2, 1);
            p
        }),
        (1, {
            let mut p = valid;
            p[6] = p[4];
            p[7] = p[5];
            p
        }),
        // x²+y²=5，但(√2,√3)不在允许的单二次域点内。
        (
            5,
            [
                q((0, 1), true, (2, 1)),
                q((0, 1), true, (3, 1)),
                r(1, 1),
                r(2, 1),
                r(-1, 1),
                r(-2, 1),
                r(2, 1),
                r(1, 1),
            ],
        ),
    ] {
        with_points(specs, |p| {
            let mut raw = [Input::small(0, 1), Input::small(rho, 1)];
            let cv = raw.each_mut().map(Input::view);
            let cap = same_carrier_overlap_capacity(3, 3).unwrap();
            let mut work = vec![0; cap.workspace_layout().capacity()];
            let err = circle(
                RationalCircleInput {
                    h: &cv[0],
                    k: &cv[0],
                    radius_squared: &cv[1],
                },
                p,
                [CCW, CCW],
                &mut work,
                &cap,
                CancellationToken::empty(),
            )
            .err()
            .unwrap();
            assert_eq!(err.code, ErrorCode::InternalInvariantViolation);
        });
    }
}

#[test]
fn line_rejects_zero_carrier_off_line_points_and_zero_length_even_if_disjoint() {
    let valid = [
        r(0, 1),
        r(0, 1),
        r(1, 1),
        r(1, 1),
        r(2, 1),
        r(2, 1),
        r(3, 1),
        r(3, 1),
    ];
    for (a, b, specs) in [
        (0, 0, valid),
        (1, -1, {
            let mut p = valid;
            p[7] = r(2, 1);
            p
        }),
        (1, -1, {
            let mut p = valid;
            p[6] = p[4];
            p[7] = p[5];
            p
        }),
        (1, -1, {
            let mut p = valid;
            p[6] = q((0, 1), true, (2, 1));
            p[7] = q((0, 1), true, (3, 1));
            p
        }),
    ] {
        with_points(specs, |p| {
            let mut raw = [Input::small(a, 1), Input::small(b, 1), Input::small(0, 1)];
            let cv = raw.each_mut().map(Input::view);
            let cap = same_carrier_overlap_capacity(2, 2).unwrap();
            let mut work = vec![0; cap.workspace_layout().capacity()];
            let err = line(
                RationalLineInput {
                    a: &cv[0],
                    b: &cv[1],
                    c: &cv[2],
                },
                p,
                &mut work,
                &cap,
                CancellationToken::empty(),
            )
            .err()
            .unwrap();
            assert_eq!(err.code, ErrorCode::InternalInvariantViolation);
        });
    }
}

#[test]
fn capacity_cancel_and_short_buffer_are_distinct_from_empty_and_leave_preflight_storage_untouched()
{
    assert_eq!(
        same_carrier_overlap_capacity(0, 1).err().unwrap().code,
        ErrorCode::InternalInvariantViolation
    );
    assert_eq!(
        same_carrier_overlap_capacity(1, 0).err().unwrap().code,
        ErrorCode::InternalInvariantViolation
    );
    assert_eq!(
        same_carrier_overlap_capacity(u64::MAX, 1)
            .err()
            .unwrap()
            .code,
        ErrorCode::RepresentationCapacityExceeded
    );
    let specs = [
        r(0, 1),
        r(0, 1),
        r(1, 1),
        r(1, 1),
        r(1, 2),
        r(1, 2),
        r(1, 3),
        r(1, 3),
    ];
    with_points(specs, |p| {
        let mut raw = [
            Input::small(1, 1),
            Input::small(-1, 1),
            Input::small(0, 1),
            Input::small(2, 1),
        ];
        let cv = raw.each_mut().map(Input::view);
        let carrier = RationalLineInput {
            a: &cv[0],
            b: &cv[1],
            c: &cv[2],
        };
        let cap = same_carrier_overlap_capacity(1, 2).unwrap();
        assert_eq!(cap.comparison_capacity().input_max_bits(), 2);
        assert_eq!(
            cap.comparison_capacity().comparison_capacity().max_bits(),
            49
        );
        let mut work = vec![0x1357; cap.workspace_layout().capacity()];
        let short = work.len() - 1;
        assert_eq!(
            line(
                carrier,
                p,
                &mut work[..short],
                &cap,
                CancellationToken::empty()
            )
            .err()
            .unwrap()
            .code,
            ErrorCode::InternalInvariantViolation
        );
        assert!(work.iter().all(|x| *x == 0x1357));
        let small = same_carrier_overlap_capacity(1, 1).unwrap();
        assert_eq!(
            line(carrier, p, &mut work, &small, CancellationToken::empty())
                .err()
                .unwrap()
                .code,
            ErrorCode::InternalInvariantViolation
        );
        assert!(work.iter().all(|x| *x == 0x1357));
        assert_eq!(
            line(
                RationalLineInput {
                    a: &cv[3],
                    ..carrier
                },
                p,
                &mut work,
                &cap,
                CancellationToken::empty()
            )
            .err()
            .unwrap()
            .code,
            ErrorCode::InternalInvariantViolation
        );
        assert!(work.iter().all(|x| *x == 0x1357));
        let state = CancellationState::new();
        state.request_cancel();
        assert_eq!(
            line(carrier, p, &mut [], &cap, state.token())
                .err()
                .unwrap()
                .code,
            ErrorCode::Cancelled
        );
        // 同一工作区在失败后可立即复用；最终成功返回实际非零分量。
        assert_eq!(
            line(carrier, p, &mut work, &cap, CancellationToken::empty())
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            circle(
                RationalCircleInput {
                    h: &cv[2],
                    k: &cv[2],
                    radius_squared: &cv[0]
                },
                p,
                [CCW, CCW],
                &mut [],
                &cap,
                state.token()
            )
            .err()
            .unwrap()
            .code,
            ErrorCode::Cancelled
        );
    });
}

#[test]
fn small_line_with_129_bit_endpoint_denominators_uses_independent_e_without_output_storage() {
    use cosmos_numeric::{IntegerSign, QuadraticRef};
    let denominator = [0, 0, 0, 0, 1];
    let almost = [u32::MAX; 4];
    let mut raw = [
        Input::small(0, 1),
        Input::small(1, 1),
        Input::new(&[1], IntegerSign::Positive, &denominator),
        Input::new(&almost, IntegerSign::Positive, &denominator),
    ];
    let cv = raw.each_mut().map(Input::view);
    let values = cv.each_ref().map(QuadraticRef::rational);
    let points = values.each_ref().map(|v| PointInput { x: v, y: v });
    let mut carrier_raw = [Input::small(1, 1), Input::small(-1, 1), Input::small(0, 1)];
    let line_values = carrier_raw.each_mut().map(Input::view);
    let carrier = RationalLineInput {
        a: &line_values[0],
        b: &line_values[1],
        c: &line_values[2],
    };
    let cap = same_carrier_overlap_capacity(1, 129).unwrap();
    assert_eq!(cap.comparison_capacity().input_max_bits(), 129);
    let mut work = vec![0x2468; cap.workspace_layout().capacity()];
    let small = same_carrier_overlap_capacity(1, 128).unwrap();
    assert_eq!(
        line(
            carrier,
            points,
            &mut work,
            &small,
            CancellationToken::empty()
        )
        .err()
        .unwrap()
        .code,
        ErrorCode::InternalInvariantViolation
    );
    assert!(work.iter().all(|x| *x == 0x2468));
    let result = line(carrier, points, &mut work, &cap, CancellationToken::empty()).unwrap();
    assert_eq!(result.len(), 1);
    let OverlapComponent::Segment(s) = result.get(0).unwrap() else {
        panic!("应保留分母超128位的非零闭段")
    };
    for (actual, expected) in s.endpoints().into_iter().zip([points[2], points[3]]) {
        assert_eq!(
            overlap_support::segment::common::compare(actual.x, expected.x, 129),
            core::cmp::Ordering::Equal
        );
        assert_eq!(
            overlap_support::segment::common::compare(actual.y, expected.y, 129),
            core::cmp::Ordering::Equal
        );
    }
}
