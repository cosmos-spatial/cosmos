#[allow(dead_code)]
mod segment_support;
use cosmos_foundation::{CancellationToken, ErrorCode};
use cosmos_intersection::*;
use cosmos_numeric::{IntegerSign, QuadraticRef};
use segment_support::common::{Input, assert_radical, small_inputs};

#[test]
fn endpoint_bits_independent_of_small_carriers_cover_large_denominators() {
    // q=2^128；0<1/q<√(1/2)<(q−1)/q<1，两个界均为规范129位分母。
    let q = [0, 0, 0, 0, 1];
    let q_minus_one = [u32::MAX; 4];
    let mut raw = [
        Input::new(&[1], IntegerSign::Positive, &q),
        Input::new(&[1], IntegerSign::Positive, &q),
        Input::new(&q_minus_one, IntegerSign::Positive, &q),
        Input::new(&q_minus_one, IntegerSign::Positive, &q),
        Input::small(1, 1),
        Input::small(0, 1),
        Input::small(0, 1),
        Input::small(1, 1),
    ];
    let values = raw.each_mut().map(Input::view);
    let points = values.each_ref().map(QuadraticRef::rational);
    let mut carrier_raw = small_inputs(segment_support::UNIT_DIAGONAL);
    let cv = carrier_raw.each_mut().map(Input::view);
    let capacity = segment_arc_capacity(1, 129).unwrap();
    assert_eq!(capacity.comparison_capacity().input_max_bits(), 129);
    assert_eq!(
        capacity
            .comparison_capacity()
            .comparison_capacity()
            .max_bits(),
        17 * 129 + 15
    );
    let mut work = vec![0xabababab; capacity.workspace_layout().capacity()];
    let mut out = vec![0xcdcdcdcd; capacity.output_layout().capacity()];
    let input = || SegmentArcInput {
        carriers: LineCircleInput {
            a: &cv[0],
            b: &cv[1],
            c: &cv[2],
            h: &cv[3],
            k: &cv[4],
            radius_squared: &cv[5],
        },
        segment_start: PointInput {
            x: &points[0],
            y: &points[1],
        },
        segment_end: PointInput {
            x: &points[2],
            y: &points[3],
        },
        arc_start: PointInput {
            x: &points[4],
            y: &points[5],
        },
        arc_end: PointInput {
            x: &points[6],
            y: &points[7],
        },
        direction: ArcDirection::Counterclockwise,
    };
    let wb = work.clone();
    let ob = out.clone();
    let too_small = segment_arc_capacity(1, 128).unwrap();
    let error = segment_arc_intersections(
        input(),
        &mut work,
        &mut out,
        &too_small,
        CancellationToken::empty(),
    )
    .err()
    .unwrap();
    assert_eq!(error.code, ErrorCode::InternalInvariantViolation);
    assert_eq!(work, wb);
    assert_eq!(out, ob);
    let result = segment_arc_intersections(
        input(),
        &mut work,
        &mut out,
        &capacity,
        CancellationToken::empty(),
    )
    .unwrap();
    assert_eq!(result.len(), 1);
    assert_radical(result.get(0).unwrap().x(), (0, 1), true, (1, 2));
    assert_radical(result.get(0).unwrap().y(), (0, 1), true, (1, 2));
}
