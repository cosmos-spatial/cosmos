mod segment_support;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::*;
use segment_support::common::{assert_radical, assert_rational_pair};
use segment_support::*;

#[test]
fn cross_domain_endpoints_select_exact_diagonal_root_and_complement() {
    // √(1/3)<√(1/2)<√(2/3)，线段两端来自不同二次域。
    let endpoints = [
        q((0, 1), true, (1, 3)),
        q((0, 1), true, (1, 3)),
        q((0, 1), true, (2, 3)),
        q((0, 1), true, (2, 3)),
        r(1, 1),
        r(0, 1),
        r(0, 1),
        r(1, 1),
    ];
    let capacity = segment_arc_capacity(1, 2).unwrap();
    let mut work = vec![0; capacity.workspace_layout().capacity()];
    let mut output = vec![0; capacity.output_layout().capacity()];
    for (direction, expected) in [
        (ArcDirection::Counterclockwise, 1),
        (ArcDirection::Clockwise, 0),
    ] {
        let result = run(
            UNIT_DIAGONAL,
            endpoints,
            direction,
            &mut work,
            &mut output,
            &capacity,
            CancellationToken::empty(),
        )
        .unwrap();
        assert_eq!(result.len(), expected);
        if expected == 1 {
            assert_radical(result.get(0).unwrap().x(), (0, 1), true, (1, 2));
            assert_radical(result.get(0).unwrap().y(), (0, 1), true, (1, 2));
        }
    }
}

#[test]
fn conjugate_endpoints_validate_shared_domain_and_both_carrier_associations() {
    // P±=(1±√2,2∓√(1/2))：x+2y=5、x²+y²=15/2，根项异号等幅。
    let p = [q((1, 1), true, (2, 1)), q((2, 1), false, (1, 2))];
    let m = [q((1, 1), false, (2, 1)), q((2, 1), true, (1, 2))];
    let endpoints = [p[0], p[1], m[0], m[1], p[0], p[1], m[0], m[1]];
    let carriers = [(1, 1), (2, 1), (-5, 1), (0, 1), (0, 1), (15, 2)];
    let capacity = segment_arc_capacity(4, 2).unwrap();
    let mut work = vec![0; capacity.workspace_layout().capacity()];
    let mut output = vec![0; capacity.output_layout().capacity()];
    for direction in [ArcDirection::Counterclockwise, ArcDirection::Clockwise] {
        let result = run(
            carriers,
            endpoints,
            direction,
            &mut work,
            &mut output,
            &capacity,
            CancellationToken::empty(),
        )
        .unwrap();
        assert_two_points_unordered(&result, [p, m]);
    }
    for index in [1, 5] {
        let mut invalid = endpoints;
        invalid[index] = q((2, 1), true, (1, 2));
        assert_eq!(
            run(
                carriers,
                invalid,
                ArcDirection::Counterclockwise,
                &mut work,
                &mut output,
                &capacity,
                CancellationToken::empty()
            )
            .err()
            .unwrap()
            .code,
            ErrorCode::InternalInvariantViolation
        );
    }
}

#[test]
fn vertical_reversed_segment_tangent_cut_and_outside_tangent_are_closed() {
    let capacity = segment_arc_capacity(2, 2).unwrap();
    let mut work = vec![0; capacity.workspace_layout().capacity()];
    let mut output = vec![0; capacity.output_layout().capacity()];
    for (x, low, high, expected) in [(1, -1, 1, 1), (1, 2, 3, 0), (0, -2, 2, 2), (2, -1, 1, 0)] {
        let endpoints = [
            r(x, 1),
            r(high, 1),
            r(x, 1),
            r(low, 1),
            r(0, 1),
            r(-1, 1),
            r(0, 1),
            r(1, 1),
        ];
        let carriers = [(1, 1), (0, 1), (-x, 1), (0, 1), (0, 1), (1, 1)];
        let result = run(
            carriers,
            endpoints,
            ArcDirection::Counterclockwise,
            &mut work,
            &mut output,
            &capacity,
            CancellationToken::empty(),
        )
        .unwrap();
        assert_eq!(result.len(), expected);
        if x == 1 && expected == 1 {
            assert_rational_pair(result.get(0).unwrap(), (1, 1), (0, 1));
        }
        if x == 0 {
            assert_two_points_unordered(&result, [[r(0, 1), r(1, 1)], [r(0, 1), r(-1, 1)]]);
        }
    }
}

#[test]
fn horizontal_endpoint_contacts_and_reversed_arc_preserve_support() {
    let capacity = segment_arc_capacity(2, 2).unwrap();
    let mut work = vec![0; capacity.workspace_layout().capacity()];
    let mut output = vec![0; capacity.output_layout().capacity()];
    let carriers = [(0, 1), (1, 1), (0, 1), (0, 1), (0, 1), (1, 1)];
    for (arc, direction) in [
        (
            [r(1, 1), r(0, 1), r(-1, 1), r(0, 1)],
            ArcDirection::Counterclockwise,
        ),
        (
            [r(-1, 1), r(0, 1), r(1, 1), r(0, 1)],
            ArcDirection::Clockwise,
        ),
    ] {
        let endpoints = [
            r(2, 1),
            r(0, 1),
            r(-2, 1),
            r(0, 1),
            arc[0],
            arc[1],
            arc[2],
            arc[3],
        ];
        let result = run(
            carriers,
            endpoints,
            direction,
            &mut work,
            &mut output,
            &capacity,
            CancellationToken::empty(),
        )
        .unwrap();
        assert_two_points_unordered(&result, [[r(-1, 1), r(0, 1)], [r(1, 1), r(0, 1)]]);
    }
}

#[test]
fn invalid_point_domains_associations_and_degeneracies_fail_even_without_real_roots() {
    let capacity = segment_arc_capacity(3, 3).unwrap();
    let mut work = vec![0; capacity.workspace_layout().capacity()];
    let mut output = vec![0; capacity.output_layout().capacity()];
    let mut cases = Vec::new();
    let mut endpoints = first_quadrant();
    endpoints[2] = endpoints[0];
    endpoints[3] = endpoints[1];
    cases.push((UNIT_DIAGONAL, endpoints));
    endpoints = first_quadrant();
    endpoints[6] = endpoints[4];
    endpoints[7] = endpoints[5];
    cases.push((UNIT_DIAGONAL, endpoints));
    endpoints = first_quadrant();
    endpoints[0] = r(1, 1);
    cases.push((UNIT_DIAGONAL, endpoints));
    // (√2,√3) 虽在半径平方5的圆上，却不是当前允许的单点共享二次域。
    endpoints = [
        r(-3, 1),
        r(3, 1),
        r(3, 1),
        r(3, 1),
        q((0, 1), true, (2, 1)),
        q((0, 1), true, (3, 1)),
        r(1, 1),
        r(2, 1),
    ];
    cases.push(([(0, 1), (1, 1), (-3, 1), (0, 1), (0, 1), (5, 1)], endpoints));
    // 载体不交时仍须拒绝弧端点(1,1)离开单位圆。
    endpoints = [
        r(-1, 1),
        r(2, 1),
        r(1, 1),
        r(2, 1),
        r(1, 1),
        r(1, 1),
        r(0, 1),
        r(1, 1),
    ];
    cases.push(([(0, 1), (1, 1), (-2, 1), (0, 1), (0, 1), (1, 1)], endpoints));
    for (carriers, endpoints) in cases {
        assert_eq!(
            run(
                carriers,
                endpoints,
                ArcDirection::Counterclockwise,
                &mut work,
                &mut output,
                &capacity,
                CancellationToken::empty()
            )
            .err()
            .unwrap()
            .code,
            ErrorCode::InternalInvariantViolation
        );
    }
}

#[test]
fn preflight_capacity_cancellation_reuse_and_output_lifetime() {
    assert_eq!(
        segment_arc_capacity(1, 0).err().unwrap().code,
        ErrorCode::InternalInvariantViolation
    );
    assert_eq!(
        segment_arc_capacity(1, u64::MAX).err().unwrap().code,
        ErrorCode::RepresentationCapacityExceeded
    );
    let capacity = segment_arc_capacity(1, 1).unwrap();
    let mut work = vec![0xabababab; capacity.workspace_layout().capacity()];
    let mut output = vec![0xcdcdcdcd; capacity.output_layout().capacity() + 1];
    for mode in 0..4 {
        let state = CancellationState::new();
        if mode == 3 {
            state.request_cancel();
        }
        let mut endpoints = first_quadrant();
        if mode == 2 {
            endpoints[2] = r(2, 1);
            endpoints[3] = r(2, 1);
        }
        let wb = work.clone();
        let ob = output.clone();
        let wlen = work.len() - usize::from(mode == 0);
        let olen = capacity.output_layout().capacity() - usize::from(mode == 1);
        let error = run(
            UNIT_DIAGONAL,
            endpoints,
            ArcDirection::Counterclockwise,
            &mut work[..wlen],
            &mut output[..olen],
            &capacity,
            state.token(),
        )
        .err()
        .unwrap();
        assert_eq!(
            error.code,
            if mode == 3 {
                ErrorCode::Cancelled
            } else {
                ErrorCode::InternalInvariantViolation
            }
        );
        assert_eq!(work, wb);
        assert_eq!(output, ob);
    }
    let result = {
        let local_capacity = segment_arc_capacity(1, 1).unwrap();
        let mut local_work = vec![0; local_capacity.workspace_layout().capacity()];
        run(
            UNIT_DIAGONAL,
            first_quadrant(),
            ArcDirection::Counterclockwise,
            &mut local_work,
            &mut output,
            &local_capacity,
            CancellationToken::empty(),
        )
        .unwrap()
    };
    assert_eq!(result.len(), 1);
    assert_radical(result.get(0).unwrap().x(), (0, 1), true, (1, 2));
    assert_radical(result.get(0).unwrap().y(), (0, 1), true, (1, 2));
    drop(result);
    assert_eq!(*output.last().unwrap(), 0xcdcdcdcd);
}
