#[allow(dead_code)]
mod overlap_support;

use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::{ArcDirection, ExactPoint, PointInput, PrimitiveFragment, QualifiedFragment,
    RationalCircleInput, RationalLineInput, interior_point_capacity, strict_fragment_interior_point};
use cosmos_numeric::{IntegerSign, QuadraticBranch, RationalRef, create_rational_from_i128, quadratic_comparison_capacity};
use overlap_support::{segment::{q, r}, with_points};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn signed(value: &RationalRef<'_, '_>) -> (i128, i128) {
    let fold = |words: &[u32]| words.iter().rev().fold(0_i128, |value, &part| (value << 32) + i128::from(part));
    let n = fold(value.numerator().magnitude().limbs());
    (if matches!(value.numerator().sign(), IntegerSign::Negative) { -n } else { n }, fold(value.denominator().limbs()))
}

fn construct(fragment: QualifiedFragment<'_, '_, '_>, banned: &[PointInput<'_, '_, '_>], bits: u64, p: u64, read: impl FnOnce(ExactPoint<'_>)) {
    let capacity = interior_point_capacity(bits, Some(p)).unwrap();
    let mut workspace = vec![35; capacity.workspace_layout().capacity()];
    let mut output = vec![53; capacity.output_layout().capacity()];
    let point = strict_fragment_interior_point(fragment, banned, &mut output, &mut workspace, &capacity, TOKEN).unwrap();
    workspace.fill(0);
    read(point);
}

#[test]
fn vertical_segment_uses_y_and_avoids_duplicate_off_carrier_projections() {
    let zero = create_rational_from_i128(0, 1).unwrap();
    let one = create_rational_from_i128(1, 1).unwrap();
    let (zero, one) = (zero.as_ref(TOKEN).unwrap(), one.as_ref(TOKEN).unwrap());
    let line = RationalLineInput { a: &one, b: &zero, c: &zero };
    let [z, o] = [r(0, 1), r(1, 1)];
    let cap = quadratic_comparison_capacity(16).unwrap();
    let mut work = vec![0; cap.amplitude_layout().capacity()];
    with_points([z, z, z, o, r(2, 1), r(1, 257), r(-1, 1), r(-2, 1)], |[a, b, off_line, outside]| {
        let original = QualifiedFragment::validate(PrimitiveFragment::Segment { line, endpoints: [a, b] }, &mut work, &cap, TOKEN).unwrap();
        for fragment in [original, original.reversed()] {
            construct(fragment, &[outside, off_line, off_line], 16, 0, |point| {
                assert_eq!(signed(point.x().as_rational().unwrap()), (0, 1));
                let (n, d) = signed(point.y().as_rational().unwrap());
                assert!(n > 0 && 257 * n < d);
            });
        }
    });
}

#[test]
fn long_arc_forward_and_reverse_select_the_first_monotone_branch() {
    let zero = create_rational_from_i128(0, 1).unwrap();
    let one = create_rational_from_i128(1, 1).unwrap();
    let (zero, one) = (zero.as_ref(TOKEN).unwrap(), one.as_ref(TOKEN).unwrap());
    let circle = RationalCircleInput { h: &zero, k: &zero, radius_squared: &one };
    let cap = quadratic_comparison_capacity(16).unwrap();
    let mut work = vec![0; cap.amplitude_layout().capacity()];
    let [z, n, o] = [r(0, 1), r(-1, 1), r(1, 1)];
    with_points([z, n, n, z, z, o, o, z], |[start, end, upper, right]| {
        let fragment = PrimitiveFragment::Arc { circle, endpoints: [start, end], direction: ArcDirection::Counterclockwise };
        let original = QualifiedFragment::validate(fragment, &mut work, &cap, TOKEN).unwrap();
        construct(original, &[right], 16, 0, |point| {
            assert_eq!(signed(point.x().as_rational().unwrap()), (1, 2));
            let (b, root) = point.y().components();
            assert_eq!(signed(b), (0, 1));
            let (branch, root) = root.unwrap();
            assert!(matches!(branch, QuadraticBranch::Negative));
            assert_eq!(signed(root), (3, 4));
        });
        construct(original.reversed(), &[], 16, 0, |point| {
            assert_eq!(signed(point.x().as_rational().unwrap()), (0, 1));
            assert_eq!(signed(point.y().as_rational().unwrap()), (1, 1));
        });
        let short = PrimitiveFragment::Arc { circle, endpoints: [right, upper], direction: ArcDirection::Counterclockwise };
        let short = QualifiedFragment::validate(short, &mut work, &cap, TOKEN).unwrap();
        construct(short, &[], 16, 0, |point| {
            assert_eq!(signed(point.x().as_rational().unwrap()), (1, 2));
            let (branch, root) = point.y().components().1.unwrap();
            assert!(matches!(branch, QuadraticBranch::Positive));
            assert_eq!(signed(root), (3, 4));
        });
    });
}

#[test]
fn near_arc_with_irrational_extremum_recovers_an_exact_strict_point() {
    let zero = create_rational_from_i128(0, 1).unwrap();
    let two = create_rational_from_i128(2, 1).unwrap();
    let (zero, two) = (zero.as_ref(TOKEN).unwrap(), two.as_ref(TOKEN).unwrap());
    let circle = RationalCircleInput { h: &zero, k: &zero, radius_squared: &two };
    let cap = quadratic_comparison_capacity(16).unwrap();
    let mut work = vec![0; cap.amplitude_layout().capacity()];
    let [z, o, n, root] = [r(0, 1), r(1, 1), r(-1, 1), q((0, 1), true, (2, 1))];
    with_points([o, n, root, z, o, o, z, root], |[start, end, ..]| {
        let arc = PrimitiveFragment::Arc { circle, endpoints: [start, end], direction: ArcDirection::Counterclockwise };
        let arc = QualifiedFragment::validate(arc, &mut work, &cap, TOKEN).unwrap();
        construct(arc, &[], 16, 8, |point| {
            let (n, d) = signed(point.x().as_rational().unwrap());
            assert!(n > d && n * n < 2 * d * d);
            let (branch, root) = point.y().components().1.unwrap();
            assert!(matches!(branch, QuadraticBranch::Negative));
            let (rn, rd) = signed(root);
            assert_eq!(rn * d * d, (2 * d * d - n * n) * rd);
        });
    });
}

#[test]
fn malformed_outside_point_and_short_buffer_never_produce_a_point() {
    let zero = create_rational_from_i128(0, 1).unwrap();
    let one = create_rational_from_i128(1, 1).unwrap();
    let (zero, one) = (zero.as_ref(TOKEN).unwrap(), one.as_ref(TOKEN).unwrap());
    let line = RationalLineInput { a: &zero, b: &one, c: &zero };
    let cap = quadratic_comparison_capacity(16).unwrap();
    let mut work = vec![0; cap.amplitude_layout().capacity()];
    let [z, o] = [r(0, 1), r(1, 1)];
    with_points([z, z, o, z, q((12, 1), true, (2, 1)), q((21, 1), true, (3, 1)), z, o], |[a, b, invalid, _]| {
        let fragment = QualifiedFragment::validate(PrimitiveFragment::Segment { line, endpoints: [a, b] }, &mut work, &cap, TOKEN).unwrap();
        let plan = interior_point_capacity(16, Some(0)).unwrap();
        let mut workspace = vec![17; plan.workspace_layout().capacity()];
        let mut output = vec![37; plan.output_layout().capacity()];
        let state = CancellationState::new();
        state.request_cancel();
        let result = strict_fragment_interior_point(fragment, &[invalid], &mut [], &mut [], &plan, state.token());
        assert_eq!(result.err().unwrap().code, ErrorCode::Cancelled);
        let result = strict_fragment_interior_point(fragment, &[invalid], &mut output, &mut [], &plan, TOKEN);
        assert_eq!(result.err().unwrap().code, ErrorCode::RepresentationCapacityExceeded);
        assert!(output.iter().all(|&word| word == 37));
        let result = strict_fragment_interior_point(fragment, &[invalid], &mut output, &mut workspace, &plan, TOKEN);
        assert_eq!(result.err().unwrap().code, ErrorCode::ContractMismatch);
        assert!(output.iter().all(|&word| word == 37));
    });
}

#[test]
fn legal_fragment_or_forbidden_point_exceeding_bit_plan_reports_capacity() {
    let zero = create_rational_from_i128(0, 1).unwrap();
    let one = create_rational_from_i128(1, 1).unwrap();
    let two = create_rational_from_i128(2, 1).unwrap();
    let (zero, one, two) = (zero.as_ref(TOKEN).unwrap(), one.as_ref(TOKEN).unwrap(), two.as_ref(TOKEN).unwrap());
    let line = RationalLineInput { a: &zero, b: &one, c: &zero };
    let scaled = RationalLineInput { a: &zero, b: &two, c: &zero };
    let cap = quadratic_comparison_capacity(16).unwrap();
    let mut work = vec![0; cap.amplitude_layout().capacity()];
    let [z, o, t] = [r(0, 1), r(1, 1), r(2, 1)];
    with_points([z, z, o, z, t, z, z, o], |[a, b, wide, _]| {
        let mut qualify = |line, end| QualifiedFragment::validate(
            PrimitiveFragment::Segment { line, endpoints: [a, end] }, &mut work, &cap, TOKEN).unwrap();
        let narrow_fragment = qualify(line, b);
        let wide_endpoint = qualify(line, wide);
        let wide_carrier = qualify(scaled, b);
        let plan = interior_point_capacity(1, Some(0)).unwrap();
        let mut scratch = vec![71; plan.workspace_layout().capacity()];
        let mut output = vec![73; plan.output_layout().capacity()];
        for (fragment, forbidden) in [(wide_endpoint, &[][..]), (wide_carrier, &[][..]), (narrow_fragment, &[wide][..])] {
            let result = strict_fragment_interior_point(fragment, forbidden, &mut output, &mut scratch, &plan, TOKEN);
            assert_eq!(result.err().unwrap().code, ErrorCode::RepresentationCapacityExceeded);
            assert!(output.iter().all(|&word| word == 73));
        }
        // 原资格许可虽宽，实际数值仍可在窄计划中成功。
        assert!(strict_fragment_interior_point(narrow_fragment, &[], &mut output, &mut scratch, &plan, TOKEN).is_ok());
    });
}
