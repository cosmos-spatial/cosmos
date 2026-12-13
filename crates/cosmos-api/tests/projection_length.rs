#![forbid(unsafe_code)]

use cosmos_api::{
    ContourClosure::Open, DirectedContour, DirectedFragment::Segment, LineProjection,
    LineProjectionFrame as Frame, MeasureInterval, MeasureUnit, WireSet,
};

fn segments(ranges: &[[[i32; 2]; 2]], frame: Frame<'_>) -> LineProjection {
    let edges = ranges.iter().map(|&[start, end]| Segment { start, end }).collect::<Vec<_>>();
    let contours = edges.iter().map(|edge| DirectedContour {
        closure: Open, fragments: core::slice::from_ref(edge),
    }).collect::<Vec<_>>();
    WireSet::from_directed_contours(&contours).unwrap().project_onto_line(frame).unwrap()
}

fn bounds(interval: MeasureInterval<'_>, bits: u32) -> (u128, u128, u64) {
    assert_eq!(interval.requested_width_bits, bits);
    assert!(matches!(interval.unit, MeasureUnit::Nanometre));
    let [lo, hi] = [interval.lower_numerator, interval.upper_numerator].map(|w| w.iter().rev()
        .fold(0u128, |a, &v| a.checked_mul(1u128 << 32).unwrap().checked_add(u128::from(v)).unwrap()));
    let f = interval.fraction_bits;
    assert!(f >= u64::from(bits) && f < 128);
    assert!(lo <= hi && hi - lo <= 1u128 << (f - u64::from(bits)));
    (lo, hi, f)
}

use cosmos_api::{
    CancellationState, CancellationToken, Disk, ErrorCode, ErrorStage, IntegerSign, Point,
    ProjectionRational as R, RawPoint32, create_point_set_i32, union_disks,
};

const AXIS: Frame<'static> = Frame::from_integers([0, 0], [1, 0]);

fn chord(cx: i32, y: i32) -> LineProjection {
    let center = Point::try_from_i32(RawPoint32::new(cx, 0)).unwrap();
    let disk = union_disks(&[Disk { center, diameter_nm: 10 }]).unwrap();
    let line = [Segment { start: [-10, y], end: [10, y] }];
    let row = WireSet::from_directed_contours(&[DirectedContour { fragments: &line, closure: Open }]).unwrap();
    row.intersect_region_ordinary(&disk).unwrap().project_onto_line(AXIS).unwrap()
}

// r²+rem=n·4^k，每步以余数能否支付 4r+1 决定下一位。
fn root(n: u128, bits: u64) -> u128 {
    let mut r = n.isqrt();
    let mut rem = n - r * r;
    for _ in 0..bits {
        rem *= 4;
        r *= 2;
        if rem > 2 * r {
            rem -= 2 * r + 1;
            r += 1;
        }
        assert!(rem < 2 * r + 1);
    }
    r
}

#[test]
fn different_root_fields_survive_union_intersection_and_non_unit_reversal() {
    let a = chord(0, 1);
    let b = chord(1, 2);
    for (p, plus) in [(a.unite(&b).unwrap(), true), (a.intersect(&b).unwrap(), false)] {
        let reversed = p.reframe(Frame::from_integers([13, 0], [-3, 0])).unwrap();
        for source in [p, reversed] {
            let length = source.measure_length(24).unwrap();
            let (lo, hi, f) = bounds(length.length().unwrap(), 24);
            assert!(f <= 100);
            // 真实长度 √24+√21±1，超算 12 位后两次开方合计误差严格小于两个末位。
            let g = f + 12;
            let sum = root(24, g) + root(21, g);
            let cut = if plus { sum + (1 << g) } else { sum - (1 << g) };
            assert!(lo << 12 <= cut && hi << 12 >= cut + 2);
        }
    }
}

#[test]
fn a_collapsed_projection_and_a_closed_endpoint_contact_both_have_zero_length() {
    let a = segments(&[[[2, 4], [5, 7]]], AXIS);
    let b = segments(&[[[5, 2], [8, 3]]], AXIS);
    for (value, count) in [
        (a.intersect(&b).unwrap(), 1),
        (segments(&[[[1, 8], [1, 9]], [[5, 2], [5, 4]]], AXIS), 2),
        (AXIS.project_points(&create_point_set_i32(&[]).unwrap()).unwrap(), 0),
    ] {
        let (length, cost) = value.measure_length_with_cost(384, CancellationToken::empty()).unwrap();
        assert_eq!(cost.edge_count, count);
        assert_eq!(cost.full_circle_walk_count, 0);
        let r = length.length().unwrap();
        assert!(r.lower_numerator.is_empty() && r.upper_numerator.is_empty());
    }
}

#[test]
fn tiny_direction_and_huge_parameters_are_refined_before_returning_a_unit_length() {
    let one = R { sign: IntegerSign::Positive, numerator: &[1], denominator: &[1, 0, 0, 0, 0, 1] };
    let zero = R { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] };
    let image = segments(&[[[3, 4], [4, 6]]], Frame::from_limbs([zero; 2], [one, zero]));
    let (length, cost) = image.measure_length_with_cost(32, CancellationToken::empty()).unwrap();
    assert!(cost.refinement_rounds > 1);
    let r = length.length().unwrap();
    assert_eq!(r.requested_width_bits, 32);
    let f = usize::try_from(r.fraction_bits).unwrap();
    assert!(f >= 96);
    let mut exact = vec![0; f / 32 + 1];
    exact[f / 32] = 1 << (f % 32);
    let le = |a: &[u32], b: &[u32]| a.len() < b.len() || a.len() == b.len() && a.iter().rev().le(b.iter().rev());
    assert!(le(r.lower_numerator, &exact) && le(&exact, r.upper_numerator));
    let state = CancellationState::new();
    state.request_cancel();
    let err = image.measure_length_with_cancel(32, state.token()).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}

#[test]
fn oblique_projection_uses_physical_nanometres_and_keeps_the_open_gap() {
    // 内积跨度依次为 4 和 3，中间间隙的内积跨度为 2。两段合计 7/√5。
    let frame = Frame::from_integers([-8, -2], [2, 1]);
    let value = segments(&[[[0, 0], [2, 0]], [[3, 0], [3, 3]]], frame);
    assert_eq!(value.interval_count(), 2);
    let length = value.measure_length(24).unwrap();
    let (lo, hi, f) = bounds(length.length().unwrap(), 24);
    assert!(f <= 100);
    let exact = 7 * root(5, f + 12);
    assert!(5 * (lo << 12) <= exact && 5 * (hi << 12) >= exact + 7);
}

#[test]
fn overlapping_shadows_count_once_and_the_gap_and_singleton_add_no_length() {
    let length = {
        let image = segments(&[
            [[0, 0], [4, 0]], [[2, 1], [6, 1]], [[10, 0], [13, 0]], [[18, 0], [18, 2]],
        ], Frame::from_integers([5, 6], [-2, 0]));
        assert_eq!(image.interval_count(), 3);
        image.measure_length(32).expect("闭投影占用 6+3 纳米")
    };
    let (lo, hi, f) = bounds(length.length().unwrap(), 32);
    assert_eq!((lo, hi), (9 << f, 9 << f));
}
