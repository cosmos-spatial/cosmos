mod support;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::*;
use cosmos_numeric::{IntegerSign, QuadraticRef};
use core::cmp::Ordering;
use support::*;

#[test]
fn translated_rational_carriers_produce_two_exact_paired_points() {
    // 按法向 (4,3)，圆心代入直线方程的分子为 −3，有向距为 −3/5（无向距 3/5）；3-4-5 方向给出两个字面有理交点。
    let mut inputs = small_inputs([(4, 1), (3, 1), (-4, 1), (1, 2), (-1, 3), (1, 1)]);
    let [a, b, c, h, k, r] = &mut inputs;
    let (a, b, c, h, k, r) = (a.view(), b.view(), c.view(), h.view(), k.view(), r.view());
    let cap = line_circle_capacity(3).unwrap();
    let mut work = vec![0xabababab; cap.workspace_layout().capacity()];
    let mut out = vec![0xcdcdcdcd; cap.output_layout().capacity()];
    let result = line_circle_candidates(
        LineCircleInput {
            a: &a,
            b: &b,
            c: &c,
            h: &h,
            k: &k,
            radius_squared: &r,
        },
        &mut work,
        &mut out,
        &cap,
        CancellationToken::empty(),
    )
    .unwrap();
    assert_eq!(result.len(), 2);
    assert_rational_pair(result.get(0).unwrap(), (1, 2), (2, 3));
    assert_rational_pair(result.get(1).unwrap(), (73, 50), (-46, 75));
}

#[test]
fn axis_tangent_empty_and_fractional_square_roots_are_exact() {
    let cases = [
        ([(1, 1), (0, 1), (-1, 1), (0, 1), (0, 1), (1, 1)], vec![((1, 1), (0, 1))]),
        ([(1, 1), (0, 1), (0, 1), (0, 1), (0, 1), (1, 1)], vec![((0, 1), (1, 1)), ((0, 1), (-1, 1))]),
        ([(0, 1), (1, 1), (0, 1), (0, 1), (0, 1), (1, 1)], vec![((-1, 1), (0, 1)), ((1, 1), (0, 1))]),
        ([(0, 1), (1, 1), (-2, 1), (0, 1), (0, 1), (1, 1)], vec![]),
        ([(0, 1), (1, 1), (0, 1), (0, 1), (0, 1), (9, 16)], vec![((-3, 4), (0, 1)), ((3, 4), (0, 1))]),
    ];
    let cap = line_circle_capacity(5).unwrap();
    let mut work = vec![0xa5a5a5a5; cap.workspace_layout().capacity()];
    let mut out = vec![0xbcbcbcbc; cap.output_layout().capacity()];
    for (input, expected) in cases {
        let mut input = small_inputs(input);
        let result = run(&mut input, &mut work, &mut out, &cap, CancellationToken::empty()).unwrap();
        assert_eq!(result.len(), expected.len());
        assert_eq!(result.is_empty(), expected.is_empty());
        for (i, (x, y)) in expected.into_iter().enumerate() {
            assert_rational_pair(result.get(i).unwrap(), x, y);
        }
        assert!(result.get(result.len()).is_none());
        assert!(result.get(usize::MAX).is_none());
    }
    for rho in [(9, 2), (2, 9)] {
        let mut input = small_inputs([(1, 1), (0, 1), (0, 1), (0, 1), (0, 1), rho]);
        let result = run(&mut input, &mut work, &mut out, &cap, CancellationToken::empty()).unwrap();
        assert_eq!(result.len(), 2);
        assert_small(result.get(0).unwrap().x().as_rational().unwrap(), 0, 1);
        assert_radical(result.get(0).unwrap().y(), (0, 1), true, rho);
        assert_radical(result.get(1).unwrap().y(), (0, 1), false, rho);
    }
}

#[test]
fn both_coordinates_share_sigma_and_rescaling_preserves_the_point_set() {
    // 3x+4y=0、ρ=2：x²=32/25、y²=18/25，xy<0，直接代入两方程。
    let cap = line_circle_capacity(6).unwrap();
    let mut work = vec![0; cap.workspace_layout().capacity()];
    let mut first_out = vec![0; cap.output_layout().capacity()];
    let mut input = small_inputs([(3, 1), (4, 1), (0, 1), (0, 1), (0, 1), (2, 1)]);
    let first = run(&mut input, &mut work, &mut first_out, &cap, CancellationToken::empty()).unwrap();
    assert_eq!(first.len(), 2);
    for (i, xpositive) in [(0, false), (1, true)] {
        let p = first.get(i).unwrap();
        assert_radical(p.x(), (0, 1), xpositive, (32, 25));
        assert_radical(p.y(), (0, 1), !xpositive, (18, 25));
    }
    for (aa, bb, swap) in [((-21, 1), (-28, 1), true), ((15, 7), (20, 7), false)] {
        let mut out = vec![0; cap.output_layout().capacity()];
        let mut input = small_inputs([aa, bb, (0, 1), (0, 1), (0, 1), (2, 1)]);
        let scaled = run(&mut input, &mut work, &mut out, &cap, CancellationToken::empty()).unwrap();
        assert_eq!(scaled.len(), 2);
        for i in 0..2 {
            let a = first.get(i).unwrap();
            let b = scaled.get(if swap { 1 - i } else { i }).unwrap();
            assert_eq!(compare(&view(a.x()), &view(b.x()), 1024), Ordering::Equal);
            assert_eq!(compare(&view(a.y()), &view(b.y()), 1024), Ordering::Equal);
        }
    }
}

#[test]
fn near_tangency_above_128_bits_keeps_zero_one_two_distinct() {
    // q=2^128。x=(q±1)/q 分别在单位圆外/内，x=1 准确相切。
    let q = [0, 0, 0, 0, 1];
    let qplus = [1, 0, 0, 0, 1];
    let qminus = [u32::MAX; 4];
    let cap = line_circle_capacity(129).unwrap();
    let mut work = vec![0; cap.workspace_layout().capacity()];
    let mut out = vec![0; cap.output_layout().capacity()];
    for (n, d, count) in [
        (&qplus[..], &q[..], 0),
        (&[1][..], &[1][..], 1),
        (&qminus[..], &q[..], 2),
    ] {
        let mut input = small_inputs([(1, 1), (0, 1), (0, 1), (0, 1), (0, 1), (1, 1)]);
        input[2] = Input::new(n, IntegerSign::Negative, d);
        let result = run(&mut input, &mut work, &mut out, &cap, CancellationToken::empty()).unwrap();
        assert_eq!(result.len(), count);
        if count == 2 {
            let mut zero = Input::small(0, 1);
            let zero = zero.view();
            let zero = QuadraticRef::rational(&zero);
            assert_eq!(
                compare(&view(result.get(0).unwrap().y()), &zero, cap.component_capacity().max_bits()),
                Ordering::Greater
            );
            assert_eq!(
                compare(&view(result.get(1).unwrap().y()), &zero, cap.component_capacity().max_bits()),
                Ordering::Less
            );
            let mut expected_x = Input::new(n, IntegerSign::Positive, d);
            let expected_x = expected_x.view();
            for i in 0..2 {
                assert_eq!(
                    compare(
                        &view(result.get(i).unwrap().x()),
                        &QuadraticRef::rational(&expected_x),
                        cap.component_capacity().max_bits()
                    ),
                    Ordering::Equal
                );
            }
        }
    }
}

#[test]
fn output_and_checked_views_outlive_input_capacity_and_workspace() {
    let mut out = vec![0; line_circle_capacity(4).unwrap().output_layout().capacity() + 3];
    let result = {
        let cap = line_circle_capacity(4).unwrap();
        let mut work = vec![0; cap.workspace_layout().capacity()];
        let mut input = small_inputs([(1, 1), (-1, 1), (0, 1), (1, 2), (1, 2), (1, 1)]);
        run(&mut input, &mut work, &mut out, &cap, CancellationToken::empty()).unwrap()
    };
    assert_eq!(result.len(), 2);
    assert_radical(result.get(0).unwrap().x(), (1, 2), true, (1, 2));
    assert_radical(result.get(0).unwrap().y(), (1, 2), true, (1, 2));
    assert_radical(result.get(1).unwrap().x(), (1, 2), false, (1, 2));
    assert_radical(result.get(1).unwrap().y(), (1, 2), false, (1, 2));
    let p = result.get(0).unwrap();
    let state = CancellationState::new();
    state.request_cancel();
    let mut root = [0; 1];
    let mut remainder = [0; 1];
    let mut threshold = [0; 1];
    assert_eq!(
        p.x()
            .quadratic_view(&mut root, &mut remainder, &mut threshold, state.token())
            .err()
            .unwrap()
            .code,
        ErrorCode::Cancelled
    );
    assert!(
        p.x()
            .quadratic_view(&mut [], &mut [], &mut [], CancellationToken::empty())
            .is_err()
    );
    assert_eq!(compare(&view(p.x()), &view(p.y()), 64), Ordering::Equal);
}

#[test]
fn preflight_failures_preserve_all_storage_then_allow_reuse() {
    let cap = line_circle_capacity(3).unwrap();
    assert_eq!(cap.component_capacity().max_bits(), 210);
    assert_eq!(cap.arithmetic_capacity().max_bits(), 423);
    assert_eq!(cap.workspace_layout().capacity(), 26 * 7 + 8 * 14);
    assert_eq!(cap.output_layout().capacity(), 16 * 7);
    assert_eq!(line_circle_capacity(0).err().unwrap().code, ErrorCode::InternalInvariantViolation);
    assert_eq!(line_circle_capacity(u64::MAX).err().unwrap().code, ErrorCode::RepresentationCapacityExceeded);
    let mut work = vec![0xabababab; cap.workspace_layout().capacity()];
    let mut out = vec![0xcdcdcdcd; cap.output_layout().capacity()];
    for mode in 0..8 {
        let mut input = small_inputs([(1, 1), (0, 1), (0, 1), (0, 1), (0, 1), (1, 1)]);
        if mode == 0 {
            input[0] = Input::small(0, 1);
        }
        if mode == 1 {
            input[5] = Input::small(0, 1);
        }
        if mode == 2 {
            input[5] = Input::small(-1, 1);
        }
        if mode == 3 {
            input[3] = Input::small(8, 1);
        }
        let wb = work.clone();
        let ob = out.clone();
        let state = CancellationState::new();
        if mode == 6 || mode == 7 {
            state.request_cancel();
            input[0] = Input::small(0, 1);
        }
        let wlen = work.len() - usize::from(mode == 4 || mode == 7);
        let olen = out.len() - usize::from(mode == 5 || mode == 7);
        let error = run(&mut input, &mut work[..wlen], &mut out[..olen], &cap, state.token())
            .err()
            .unwrap();
        assert_eq!(
            error.code,
            if mode >= 6 {
                ErrorCode::Cancelled
            } else {
                ErrorCode::InternalInvariantViolation
            }
        );
        assert_eq!((error.stage, error.input_index), (None, None));
        assert_eq!(work, wb);
        assert_eq!(out, ob);
    }
    let mut input = small_inputs([(1, 1), (0, 1), (0, 1), (0, 1), (0, 1), (1, 1)]);
    let result = run(&mut input, &mut work, &mut out, &cap, CancellationToken::empty()).unwrap();
    assert_eq!(result.len(), 2);
    assert_rational_pair(result.get(0).unwrap(), (0, 1), (1, 1));
    assert_rational_pair(result.get(1).unwrap(), (0, 1), (-1, 1));
}
