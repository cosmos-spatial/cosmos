#![forbid(unsafe_code)]
use cosmos_api::{
    ContourClosure::Open, DirectedContour, DirectedFragment::Segment, IntegerSign,
    LineProjection, LineProjectionFrame as Frame, WireSet,
};

const AXIS: Frame<'static> = Frame::from_integers([0, 0], [1, 0]);

fn pieces(intervals: &[[i32; 2]]) -> LineProjection {
    let edges: Vec<_> = intervals.iter().enumerate().map(|(i, &[x, u])| {
        let y = 10 * i32::try_from(i).unwrap();
        Segment { start: [x, y], end: [u, y + i32::from(x == u)] }
    }).collect();
    let paths: Vec<_> = edges.iter().map(|edge| DirectedContour {
        closure: Open, fragments: core::slice::from_ref(edge),
    }).collect();
    WireSet::from_directed_contours(&paths).unwrap().project_onto_line(AXIS).unwrap()
}

fn ranges(value: &LineProjection) -> Vec<[i32; 2]> {
    (0..value.interval_count()).map(|i| {
        let item = value.interval(i).unwrap();
        let pair = [item.start, item.end].map(|v| {
            assert!(v.radical().is_none());
            assert_eq!(v.center().denominator_limbs(), [1]);
            match (v.center().sign(), v.center().numerator_limbs()) {
                (IntegerSign::Zero, []) => 0,
                (IntegerSign::Positive, [n]) => i32::try_from(*n).unwrap(),
                (IntegerSign::Negative, [n]) => -i32::try_from(*n).unwrap(),
                _ => panic!("预期整值端点"),
            }
        });
        assert_eq!(item.is_point, pair[0] == pair[1]);
        pair
    }).collect()
}

#[test]
fn two_closed_intervals_that_touch_have_a_singleton_intersection() {
    let a = pieces(&[[1, 4]]);
    let b = pieces(&[[4, 7]]);
    let hit = a.intersect(&b).expect("闭端相接时投影交集保留接点");
    assert_eq!(ranges(&hit), [[4, 4]]);
}

use cosmos_api::{
    CancellationState, CancellationToken, Disk, ErrorCode, ErrorStage, Point, QuadraticBranch,
    RawPoint32, create_point_set_i32, union_disks,
};

#[test]
fn staggered_containment_gaps_and_singletons_are_set_operations_in_both_orders() {
    let a = pieces(&[[-9, -7], [-5, 3], [5, 5], [7, 12], [18, 18]]);
    let b = pieces(&[[-7, -5], [-2, -2], [1, 4], [5, 5], [8, 10], [12, 16], [20, 21]]);
    for (a, b) in [(&a, &b), (&b, &a)] {
        assert_eq!(ranges(&a.unite(b).unwrap()), [[-9, 4], [5, 5], [7, 16], [18, 18], [20, 21]]);
        assert_eq!(ranges(&a.intersect(b).unwrap()),
            [[-7, -7], [-5, -5], [-2, -2], [1, 3], [5, 5], [8, 10], [12, 12]]);
    }
}

#[test]
fn exact_but_separate_frames_and_identical_borrows_outlive_inputs() {
    let (left, right, union) = {
        let a = pieces(&[[0, 0], [1, 2]]);
        let b = pieces(&[[0, 0], [1, 2]]);
        let token = CancellationToken::empty();
        let (left, single) = a.unite_with_cost(&a, token).unwrap();
        let (right, pair) = a.intersect_with_cost(&b, token).unwrap();
        assert_eq!(single.borrowed_bytes * 2, pair.borrowed_bytes);
        assert_eq!(single.projected_edge_count, 0);
        assert_eq!(pair.projected_edge_count, 0);
        let empty = AXIS.project_points(&create_point_set_i32(&[]).unwrap()).unwrap();
        assert!(empty.intersect(&a).unwrap().is_empty());
        assert!(a.intersect(&empty).unwrap().is_empty());
        assert!(empty.unite(&empty).unwrap().is_empty());
        (left, right, empty.unite(&a).unwrap())
    };
    for value in [left, right, union] {
        assert_eq!(ranges(&value), [[0, 0], [1, 2]]);
        assert_eq!(value.frame().unwrap().direction[0].numerator_limbs(), [1]);
    }
}

fn chord(cx: i32, y: i32) -> LineProjection {
    let center = Point::try_from_i32(RawPoint32::new(cx, 0)).unwrap();
    let disk = union_disks(&[Disk { center, diameter_nm: 10 }]).unwrap();
    let line = [Segment { start: [-10, y], end: [10, y] }];
    let row = WireSet::from_directed_contours(&[DirectedContour { fragments: &line, closure: Open }]).unwrap();
    row.intersect_region_ordinary(&disk).unwrap().project_onto_line(AXIS).unwrap()
}

#[test]
fn intersecting_chord_images_keep_endpoints_from_two_distinct_quadratic_fields() {
    let a = chord(0, 1);
    let b = chord(1, 2);
    for (value, expected) in [
        (a.unite(&b).unwrap(), [(0, 24), (1, 21)]),
        (b.intersect(&a).unwrap(), [(1, 21), (0, 24)]),
    ] {
        assert_eq!(value.interval_count(), 1);
        let item = value.interval(0).unwrap();
        assert!(!item.is_point);
        for (i, v) in [item.start, item.end].into_iter().enumerate() {
            let (m, r) = expected[i];
            let center = v.center();
            assert_eq!(center.denominator_limbs(), [1]);
            if m == 0 { assert!(matches!(center.sign(), IntegerSign::Zero)); }
            else {
                assert!(matches!(center.sign(), IntegerSign::Positive));
                assert_eq!(center.numerator_limbs(), [m]);
            }
            let (sign, root) = v.radical().unwrap();
            assert_eq!(matches!(sign, QuadraticBranch::Positive), i == 1);
            assert_eq!(root.numerator_limbs(), [r]);
            assert_eq!(root.denominator_limbs(), [1]);
        }
    }
}

#[test]
fn one_over_a_large_squared_norm_is_a_real_gap() {
    let frame = Frame::from_integers([0, 0], [1, i64::MAX]);
    let image = |x| frame.project_point(Point::try_from_i32(RawPoint32::new(x, 0)).unwrap()).unwrap();
    let a = image(0);
    let b = image(1);
    assert!(a.intersect(&b).unwrap().is_empty());
    let out = a.unite(&b).unwrap();
    assert_eq!(out.interval_count(), 2);
    assert!(out.interval(0).unwrap().is_point);
    let positive = out.interval(1).unwrap();
    assert!(positive.is_point);
    assert_eq!(positive.start.center().numerator_limbs(), [1]);
    assert_eq!(positive.start.center().denominator_limbs(), [2, 0, u32::MAX, 0x3fff_ffff]);
}

#[test]
fn different_anchors_and_directions_are_rejected_even_for_empty_results() {
    let empty = create_point_set_i32(&[]).unwrap();
    let a = AXIS.project_points(&empty).unwrap();
    let state = CancellationState::new();
    state.request_cancel();
    for (o, d) in [([1, 0], [1, 0]), ([0, 1], [1, 0]), ([0, 0], [-1, 0]), ([0, 0], [2, 0])] {
        let b = Frame::from_integers(o, d).project_points(&empty).unwrap();
        for error in [a.unite(&b).err().unwrap(), b.intersect(&a).err().unwrap()] {
            assert_eq!((error.code, error.stage), (ErrorCode::ContractMismatch, Some(ErrorStage::InputValidation)));
        }
        for err in [a.unite_with_cancel(&b, state.token()).err().unwrap(),
                    a.intersect_with_cancel(&a, state.token()).err().unwrap()] {
            assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
        }
    }
}
