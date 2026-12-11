use super::{
    TOKEN, int,
    overlap_support::{
        assert_point,
        segment::{q, r},
        with_points,
    },
    point_slots, views, work,
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{PointInput, PointInterpolation, interpolate_point_pair};
use cosmos_numeric::{
    FieldStorage,
    IntegerSign::{Negative, Positive, Zero},
    create_rational_from_i128,
};

#[test]
fn pair_interpolation_rebases_related_fields_and_cancels_radical() {
    let z = r(0, 1);
    with_points(
        [
            q((0, 1), true, (2, 1)),
            z,
            q((2, 1), false, (8, 1)),
            r(4, 1),
            z,
            z,
            q((0, 1), true, (2, 1)),
            q((0, 1), true, (8, 1)),
        ],
        |[p, right, z, u]| {
            let third = create_rational_from_i128(1, 3).unwrap();
            let half = create_rational_from_i128(1, 2).unwrap();
            let mut words = work([4; 10], 4);
            let mut storage = FieldStorage::from_buffer(&mut words, [4; 10], 4).unwrap();
            let mut output = [[[[0; 4]; 2]; 2]; 2];
            for (points, t, expected) in [
                ([p, right], third.as_ref(TOKEN).unwrap(), [r(2, 3), r(4, 3)]),
                (
                    [z, u],
                    half.as_ref(TOKEN).unwrap(),
                    [q((0, 1), true, (1, 2)), q((0, 1), true, (2, 1))],
                ),
            ] {
                let PointInterpolation::InDomain(point) = interpolate_point_pair(
                    points,
                    &t,
                    point_slots(&mut output),
                    &mut storage,
                    TOKEN,
                )
                .unwrap() else {
                    panic!("同域内分应闭合");
                };
                let [x, y] = views(&point);
                assert_point(PointInput { x: &x, y: &y }, expected);
            }
        },
    );
}

#[test]
fn interpolation_distinguishes_endpoint_repeat_outside_and_failures() {
    let zero = int(Zero, &[]);
    let one = int(Positive, &[1]);
    let two = int(Positive, &[2]);
    let neg = int(Negative, &[1]);
    let half = create_rational_from_i128(1, 2).unwrap();
    let half = half.as_ref(TOKEN).unwrap();
    let s = |d| q((0, 1), true, (d, 1));
    let z = r(0, 1);
    with_points(
        [s(2), z, z, s(3), s(2), s(3), z, z],
        |[p, q, invalid, _]| {
            let mut output = [[[[45; 4]; 2]; 2]; 2];
            let mut words = work([4; 10], 4);
            let mut storage = FieldStorage::from_buffer(&mut words, [4; 10], 4).unwrap();
            for (points, t, expected) in [
                ([p, q], &zero, [s(2), z]),
                ([p, q], &one, [z, s(3)]),
                ([p, p], &half, [s(2), z]),
            ] {
                let PointInterpolation::InDomain(point) = interpolate_point_pair(
                    points,
                    t,
                    point_slots(&mut output),
                    &mut storage,
                    TOKEN,
                )
                .unwrap() else {
                    panic!("闭区间端点和重复点均有精确像");
                };
                let [x, y] = views(&point);
                assert_point(PointInput { x: &x, y: &y }, expected);
            }
            output = [[[[45; 4]; 2]; 2]; 2];
            assert!(matches!(
                interpolate_point_pair(
                    [p, q],
                    &half,
                    point_slots(&mut output),
                    &mut storage,
                    TOKEN
                )
                .unwrap(),
                PointInterpolation::OutsideDomain
            ));
            assert_eq!(output, [[[[45; 4]; 2]; 2]; 2]);
            for (points, t) in [([p, q], &neg), ([p, q], &two), ([p, invalid], &zero)] {
                assert_eq!(
                    interpolate_point_pair(
                        points,
                        t,
                        point_slots(&mut output),
                        &mut storage,
                        TOKEN
                    )
                    .err()
                    .unwrap()
                    .code,
                    ErrorCode::ContractMismatch
                );
            }
            let mut empty = FieldStorage::from_buffer(&mut [], [0; 10], 0).unwrap();
            let cancelled = CancellationState::new();
            cancelled.request_cancel();
            for (token, error) in [
                (TOKEN, ErrorCode::RepresentationCapacityExceeded),
                (cancelled.token(), ErrorCode::Cancelled),
            ] {
                assert_eq!(
                    interpolate_point_pair(
                        [p, q],
                        &half,
                        point_slots(&mut output),
                        &mut empty,
                        token
                    )
                    .err()
                    .unwrap()
                    .code,
                    error
                );
            }
            assert_eq!(output, [[[[45; 4]; 2]; 2]; 2]);
        },
    );
}
