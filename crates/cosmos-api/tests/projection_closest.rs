#![forbid(unsafe_code)]

use cosmos_api::{
    ContourClosure::Open, DirectedContour, DirectedFragment::Segment, LineProjection,
    LineProjectionFrame as Frame, WireSet,
};

fn segments(ranges: &[[[i32; 2]; 2]], frame: Frame<'_>) -> LineProjection {
    let edges = ranges.iter().map(|&[start, end]| Segment { start, end }).collect::<Vec<_>>();
    let contours = edges.iter().map(|edge| DirectedContour {
        closure: Open, fragments: core::slice::from_ref(edge),
    }).collect::<Vec<_>>();
    WireSet::from_directed_contours(&contours).unwrap().project_onto_line(frame).unwrap()
}

use cosmos_api::IntegerSign;

fn expect_integer(span: &LineProjection, endpoints: [i64; 2]) {
    assert_eq!(span.interval_count(), 1);
    let row = span.interval(0).unwrap();
    assert_eq!(row.is_point, endpoints[0] == endpoints[1]);
    for (q, n) in [row.start, row.end].into_iter().zip(endpoints) {
        assert!(q.radical().is_none());
        let c = q.center();
        assert_eq!(c.denominator_limbs(), [1]);
        let sign = match c.sign() { IntegerSign::Negative => -1, IntegerSign::Zero => 0, IntegerSign::Positive => 1 };
        let absolute = c.numerator_limbs().iter().rev().fold(0i64, |a, &b| (a << 32) + i64::from(b));
        assert_eq!(sign * absolute, n);
    }
}

use core::cmp::Ordering::Equal;
use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, CancellationToken, DirectedFragment::Arc,
    ErrorCode, ErrorStage, Point, RawPoint32, create_point_set_i32,
};

const X: Frame<'static> = Frame::from_integers([0, 0], [1, 0]);

fn crossing(cx: i32, y: i32, axis: Frame<'_>) -> LineProjection {
    let arc = [Arc { start: [cx + 11, 0], end: [cx, 11], center: [cx, 0], direction: Counterclockwise }];
    let edge = [Segment { start: [cx, y], end: [cx + 12, y] }];
    let wire = |fragments: &[_]| WireSet::from_directed_contours(&[DirectedContour { fragments, closure: Open }]).unwrap();
    let hit = wire(&arc).intersect_ordinary(&wire(&edge)).unwrap();
    let image = hit.project_onto_line(axis).unwrap();
    let row = image.interval(0).unwrap();
    assert_eq!(image.interval_count(), 1);
    assert!(row.is_point && row.start.radical().is_some());
    image
}

#[test]
fn distinct_quadratic_roots_and_related_equal_gaps_have_exact_winners() {
    let a = crossing(0, 1, X).unite(&crossing(50, 3, X)).unwrap();
    let b = crossing(8, 2, X).unite(&crossing(58, 4, X)).unwrap();
    // √112−√105 = 7/(√112+√105) > 3/(√120+√117) = √120−√117。
    // 两对起始中心差同为 8，第二段更短。跨对间距必大于 30。
    let span = a.closest_span(&b).unwrap();
    let row = span.interval(0).unwrap();
    for (v, c, r) in [(row.start, 50, 112), (row.end, 58, 105)] {
        assert_eq!(v.center().numerator_limbs(), [c]);
        let (branch, root) = v.radical().unwrap();
        assert!(matches!(branch, cosmos_api::QuadraticBranch::Positive));
        assert_eq!(root.numerator_limbs(), [r]);
    }
    let b = crossing(8, 1, X).unite(&crossing(58, 3, X)).unwrap();
    let both = b.closest_span(&a).unwrap();
    let chosen = both.interval(0).unwrap();
    assert!(chosen.start.center().numerator_limbs().is_empty());
    assert_eq!(chosen.end.center().numerator_limbs(), [8]);
    for v in [chosen.start, chosen.end] {
        assert_eq!(v.radical().unwrap().1.numerator_limbs(), [120]);
    }
    assert_eq!(a.compare_gap_nm(&b, 8).unwrap(), Some(Equal));
}

#[test]
fn a_continuum_of_contacts_selects_the_first_point_and_outlives_its_owners() {
    let span = {
        let a = segments(&[[[0, 0], [13, 0]], [[20, 0], [24, 0]]], X);
        let b = segments(&[[[2, 1], [5, 1]], [[9, 2], [10, 2]], [[20, 4], [20, 6]]], X);
        expect_integer(&a.closest_span(&a).unwrap(), [0, 0]);
        let (span, cost) = b.closest_span_with_cost(&a, CancellationToken::empty()).unwrap();
        assert_eq!(cost.projected_edge_count, 0);
        assert_eq!(cost.result_allocation_bytes, span.allocation_bytes());
        span
    };
    expect_integer(&span, [2, 2]);
    let length = span.measure_length(64).unwrap();
    assert!(length.length().unwrap().upper_numerator.is_empty());
    let p = segments(&[[[0, 1], [2, 1]]], X);
    expect_integer(&span.closest_span(&p).unwrap(), [2, 2]);
}

#[test]
fn an_oblique_span_measures_the_physical_gap_and_subnanometre_separation_stays_positive() {
    let f = Frame::from_integers([2, 1], [3, 4]);
    let a = segments(&[[[2, 1], [5, 5]]], f);
    let b = segments(&[[[11, 13], [14, 17]]], f);
    let bridge = a.closest_span(&b).unwrap();
    expect_integer(&bridge, [1, 3]);
    assert_eq!(a.compare_gap_nm(&b, 10).unwrap(), Some(Equal));
    let length = bridge.measure_length(24).unwrap();
    let interval = length.length().unwrap();
    for bound in [interval.lower_numerator, interval.upper_numerator] {
        let actual = bound.iter().rev().fold(0u128, |a, &b| (a << 32) + u128::from(b));
        assert_eq!(actual, 10u128 << interval.fraction_bits);
    }
    let f = Frame::from_integers([0, 0], [1, i64::MAX]);
    let at = |x| f.project_point(Point::try_from_i32(RawPoint32::new(x, 0)).unwrap()).unwrap();
    let image = at(0).closest_span(&at(1)).unwrap();
    assert!(!image.interval(0).unwrap().is_point);
    assert_eq!(image.interval(0).unwrap().end.center().numerator_limbs(), [1]);
}

#[test]
fn empty_input_has_no_closest_pair_and_does_not_hide_a_frame_mismatch() {
    let set = create_point_set_i32(&[]).unwrap();
    let empty = X.project_points(&set).unwrap();
    let other = Frame::from_integers([1, 0], [1, 0]).project_points(&set).unwrap();
    let line = segments(&[[[2, 0], [3, 0]]], X);
    assert!(line.closest_span(&empty).unwrap().is_empty());
    assert!(empty.closest_span(&empty).unwrap().is_empty());
    let error = empty.closest_span(&other).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::ContractMismatch, Some(ErrorStage::InputValidation)));
    let state = CancellationState::new();
    state.request_cancel();
    let error = empty.closest_span_with_cancel(&other, state.token()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}

#[test]
fn a_reversed_axis_chooses_the_first_of_two_equal_bridges_in_parameter_order() {
    let forward = Frame::from_integers([0, 0], [1, 0]);
    let reversed = Frame::from_integers([0, 0], [-1, 0]);
    let a = segments(&[[[0, 0], [4, 0]], [[12, 1], [14, 1]]], reversed);
    let b = segments(&[[[7, 2], [9, 2]]], reversed);
    let span = a.closest_span(&b).expect("反向等距时选择参数靠前的一段");
    expect_integer(&span, [-12, -9]);
    expect_integer(&b.closest_span(&a).unwrap(), [-12, -9]);
    let a = a.reframe(forward).unwrap();
    let b = b.reframe(forward).unwrap();
    expect_integer(&a.closest_span(&b).unwrap(), [4, 7]);
}
