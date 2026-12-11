#[allow(dead_code)]
mod overlap_support;

use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::{ArcDirection, FragmentPointLocation, PrimitiveFragment, QualifiedFragment, RationalCircleInput, RationalLineInput};
use cosmos_numeric::{create_rational_from_i128, quadratic_comparison_capacity};
use overlap_support::{segment::{q, r}, with_points};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn line_locations_distinguish_errors_and_preserve_wider_split_endpoint() {
    use FragmentPointLocation::{End, Interior, Outside, Start};
    let zero = create_rational_from_i128(0, 1).unwrap();
    let zero = zero.as_ref(TOKEN).unwrap();
    let one = create_rational_from_i128(1, 1).unwrap();
    let one = one.as_ref(TOKEN).unwrap();
    let line = RationalLineInput { a: &zero, b: &one, c: &zero };
    let narrow = quadratic_comparison_capacity(1).unwrap();
    let cap = quadratic_comparison_capacity(16).unwrap();
    let mut work = vec![0; cap.amplitude_layout().capacity()];
    let [z, o] = [r(0, 1), r(1, 1)];
    with_points([z, z, o, z, r(1, 257), z, z, o], |[start, end, interior, off_line]| {
        let fragment = PrimitiveFragment::Segment { line, endpoints: [start, end] };
        let qualified = QualifiedFragment::validate(fragment, &mut work, &narrow, TOKEN).unwrap();
        for (point, expected) in [(start, Start), (end, End), (interior, Interior), (off_line, Outside)] {
            assert_eq!(qualified.locate_point(point, &mut work, &cap, TOKEN).unwrap(), expected);
        }
        let mut short = vec![42; cap.amplitude_layout().capacity() - 1];
        assert_eq!(qualified.locate_point(start, &mut short, &cap, TOKEN).err().unwrap().code,
                   ErrorCode::InternalInvariantViolation);
        assert!(short.iter().all(|word| *word == 42));
        let state = CancellationState::new();
        state.request_cancel();
        assert_eq!(qualified.split_at(interior, &mut [], &cap, state.token()).err().unwrap().code, ErrorCode::Cancelled);

        for point in [start, end, off_line] {
            assert_eq!(qualified.split_at(point, &mut work, &cap, TOKEN).err().unwrap().code, ErrorCode::ContractMismatch);
        }
        let [left, right] = qualified.split_at(interior, &mut work, &cap, TOKEN).unwrap();
        work.fill(73);
        assert_eq!(left.locate_point(interior, &mut work, &cap, TOKEN).unwrap(), End);
        assert_eq!(right.locate_point(interior, &mut work, &cap, TOKEN).unwrap(), Start);
        // 调用方只给原片位宽时，子片新增的分母须被预检拒绝。
        assert_eq!(left.locate_point(start, &mut work, &narrow, TOKEN).err().unwrap().code,
                   ErrorCode::InternalInvariantViolation);
        assert_eq!(qualified.reversed().locate_point(end, &mut work, &cap, TOKEN).unwrap(), Start);
        assert_eq!(qualified.reversed().reversed().locate_point(end, &mut work, &cap, TOKEN).unwrap(), End);
        let degenerate = PrimitiveFragment::Segment { line, endpoints: [start, start] };
        assert_eq!(QualifiedFragment::validate(degenerate, &mut work, &cap, TOKEN).err().unwrap().code,
                   ErrorCode::InternalInvariantViolation);
    });
}

#[test]
fn exact_long_arc_crosses_cut_and_splits_without_changing_traversal() {
    use FragmentPointLocation::{End, Interior, Outside, Start};
    let zero = create_rational_from_i128(0, 1).unwrap();
    let zero = zero.as_ref(TOKEN).unwrap();
    let one = create_rational_from_i128(1, 1).unwrap();
    let one = one.as_ref(TOKEN).unwrap();
    let circle = RationalCircleInput { h: &zero, k: &zero, radius_squared: &one };
    let cap = quadratic_comparison_capacity(16).unwrap();
    let mut work = vec![0; cap.amplitude_layout().capacity()];
    let [z, n] = [r(0, 1), r(-1, 1)];
    let root = q((0, 1), true, (1, 2));
    with_points([z, n, n, z, root, root, r(-3, 5), r(-4, 5)], |[start, end, mid, excluded]| {
        let fragment = PrimitiveFragment::Arc { circle, endpoints: [start, end], direction: ArcDirection::Counterclockwise };
        let qualified = QualifiedFragment::validate(fragment, &mut work, &cap, TOKEN).unwrap();
        for (arc, [first, last]) in [(qualified, [start, end]), (qualified.reversed(), [end, start])] {
            let locate = |arc: QualifiedFragment<'_, '_, '_>, point, work: &mut [u32]| arc.locate_point(point, work, &cap, TOKEN).unwrap();
            assert_eq!(locate(arc, first, &mut work), Start);
            assert_eq!(locate(arc, last, &mut work), End);
            assert_eq!(locate(arc, mid, &mut work), Interior);
            assert_eq!(locate(arc, excluded, &mut work), Outside);
            let [left, right] = arc.split_at(mid, &mut work, &cap, TOKEN).unwrap();
            assert_eq!(locate(left, first, &mut work), Start);
            assert_eq!(locate(left, mid, &mut work), End);
            assert_eq!(locate(right, mid, &mut work), Start);
            assert_eq!(locate(right, last, &mut work), End);
            assert_eq!(locate(left, last, &mut work), Outside);
            assert_eq!(locate(right, first, &mut work), Outside);
            assert_eq!(locate(left, excluded, &mut work), Outside);
            assert_eq!(locate(right, excluded, &mut work), Outside);
        }
        with_points([z, z, q((0, 1), true, (2, 1)), q((0, 1), true, (3, 1)), z, z, z, z], |[off_circle, invalid, ..]| {
            assert_eq!(qualified.locate_point(off_circle, &mut work, &cap, TOKEN).unwrap(), Outside);
            assert_eq!(qualified.locate_point(invalid, &mut work, &cap, TOKEN).err().unwrap().code, ErrorCode::ContractMismatch);
        });
    });
}
