#![forbid(unsafe_code)]

use cosmos_api::{
    IntegerSign, LineProjection, LineProjectionFrame as Frame, Region, RegionRational,
};

fn parts(value: RegionRational<'_>) -> (i64, u64) {
    let read = |words: &[u32]| words.iter().rev()
        .fold(0u64, |a, &b| a.checked_mul(1u64 << 32).unwrap().checked_add(u64::from(b)).unwrap());
    let sign = match value.sign() {
        IntegerSign::Negative => -1, IntegerSign::Zero => 0, IntegerSign::Positive => 1,
    };
    (sign * i64::try_from(read(value.numerator_limbs())).unwrap(), read(value.denominator_limbs()))
}

fn ranges(projection: &LineProjection) -> Vec<[(i64, u64); 2]> {
    (0..projection.interval_count()).map(|i| {
        let item = projection.interval(i).unwrap();
        let pair = [item.start, item.end].map(|v| {
            assert!(v.radical().is_none());
            parts(v.center())
        });
        assert_eq!(item.is_point, pair[0] == pair[1]);
        pair
    }).collect()
}

#[test]
fn a_reversed_vertical_unit_swaps_the_two_ends_without_moving_the_points() {
    let plate = Region::rectangle([1, 2], [3, 10]).unwrap();
    let axis = Frame::from_integers([6, 2], [0, 2]);
    let original = plate.project_onto_line(axis).unwrap();
    assert_eq!(ranges(&original), [[(0, 1), (4, 1)]]);
    let frame = Frame::from_integers([6, 8], [0, -4]);
    let changed = original.reframe(frame).expect("同一竖线上移动锚点并反转方向");
    assert_eq!(ranges(&changed), [[(-1, 2), (3, 2)]]);
    let view = changed.frame().unwrap();
    assert_eq!(view.origin.map(parts), [(6, 1), (8, 1)]);
    assert_eq!(view.direction.map(parts), [(0, 1), (-4, 1)]);
}

use cosmos_api::{
    CancellationState, CancellationToken, ContourClosure::Open, DirectedContour, DirectedFragment::Segment,
    Disk, ErrorCode, ErrorStage, Point, ProjectionRational as R, QuadraticBranch, RawPoint32, WireSet,
    create_point_set_i32, union_disks,
};

const ZERO: R<'static> = R { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] };
const ONE: R<'static> = R { sign: IntegerSign::Positive, numerator: &[1], denominator: &[1] };
const HALF: R<'static> = R { sign: IntegerSign::Positive, numerator: &[1], denominator: &[2] };
const X: Frame<'static> = Frame::from_integers([0, 0], [1, 0]);

#[test]
fn a_negative_fractional_ratio_reverses_record_order_and_preserves_singletons() {
    let frame = Frame::from_integers([3, 4], [2, -1]);
    let changed = {
        let set = create_point_set_i32(&[
            RawPoint32::new(1, 5), RawPoint32::new(7, 2), RawPoint32::new(9, 1),
        ]).unwrap();
        let target = Frame::from_limbs(
            [R { numerator: &[9], ..ONE }, ONE],
            [R { sign: IntegerSign::Negative, ..ONE }, HALF],
        );
        let (changed, cost) = frame.project_points(&set).unwrap()
            .reframe_with_cost(target, CancellationToken::empty()).unwrap();
        assert_eq!(cost.projected_edge_count, 0);
        changed
    };
    assert_eq!(ranges(&changed), [0, 2, 8].map(|i| [(i, 1); 2]));
    assert_eq!(ranges(&changed.reframe(frame).unwrap()), [-1, 2, 3].map(|i| [(i, 1); 2]));
}

#[test]
fn opposite_quadratic_branches_remain_normalized_and_compose() {
    let center = Point::try_from_i32(RawPoint32::new(1, 0)).unwrap();
    let disk = union_disks(&[Disk { center, diameter_nm: 10 }]).unwrap();
    let edge = [Segment { start: [-8, 2], end: [8, 2] }];
    let wire = WireSet::from_directed_contours(&[DirectedContour { closure: Open, fragments: &edge }]).unwrap();
    let curve = wire.intersect_region_ordinary(&disk).unwrap();
    let original = curve.project_onto_line(X).unwrap();
    let t = Frame::from_limbs(
        [R { numerator: &[3], ..HALF }, ZERO],
        [R { sign: IntegerSign::Negative, numerator: &[2], denominator: &[3] }, ZERO],
    );
    let changed = original.reframe(t).unwrap();
    let again = changed.reframe(X).unwrap();
    // 旧区间 1±√21，新参数 u=−3(x−3/2)/2。
    for (p, c, r) in [(&changed, (3, 4), (189, 4)), (&again, (1, 1), (21, 1))] {
        assert_eq!(p.interval_count(), 1);
        let item = p.interval(0).unwrap();
        assert!(!item.is_point);
        for (i, v) in [item.start, item.end].into_iter().enumerate() {
            assert_eq!(parts(v.center()), c);
            let (sign, root) = v.radical().unwrap();
            assert_eq!(parts(root), r);
            assert_eq!(matches!(sign, QuadraticBranch::Positive), i == 1);
        }
    }
    assert_eq!(original.unite(&changed).err().unwrap().code, ErrorCode::ContractMismatch);
    let second = curve.project_onto_line(t).unwrap();
    assert_eq!(changed.intersect(&second).unwrap().interval_count(), 1);
}

#[test]
fn a_common_line_can_be_reframed_explicitly_before_intersection() {
    let other = Frame::from_integers([-3, 0], [2, 0]);
    let left = Region::rectangle([1, 0], [4, 3]).unwrap().project_onto_line(X).unwrap();
    let right = Region::rectangle([4, 9], [9, 10]).unwrap().project_onto_line(other).unwrap();
    let a = left.reframe(other).unwrap();
    assert_eq!(ranges(&a.intersect(&right).unwrap()), [[(7, 2); 2]]);
    assert_eq!(ranges(&a.unite(&right).unwrap().reframe(X).unwrap()), [[(1, 1), (9, 1)]]);
}

#[test]
fn coincidence_is_exact_even_on_an_empty_projection_and_cancel_precedes_invalid_input() {
    let empty = X.project_points(&create_point_set_i32(&[]).unwrap()).unwrap();
    let tiny = R { denominator: &[1, 0, 0, 0, 0, 1], ..ONE };
    let shifted = Frame::from_limbs([tiny, ZERO], [tiny, ZERO]);
    let reframed = empty.reframe(shifted).unwrap();
    assert!(reframed.is_empty());
    assert_eq!(reframed.frame().unwrap().origin[0].denominator_limbs(), tiny.denominator);
    for bad in [
        Frame::from_limbs([ZERO, tiny], [ONE, ZERO]),
        Frame::from_limbs([ZERO, ZERO], [ONE, tiny]),
        Frame::from_limbs([ZERO, ZERO], [R { numerator: &[2], denominator: &[2], ..ONE }, ZERO]),
        Frame::from_integers([0, 0], [0, 0]),
        Frame::from_integers([0, 0], [0, 1]),
    ] {
        let err = empty.reframe(bad).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::ContractMismatch, Some(ErrorStage::InputValidation)));
    }
    let state = CancellationState::new();
    state.request_cancel();
    let err = empty.reframe_with_cancel(Frame::from_integers([0, 0], [0, 0]), state.token()).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}
