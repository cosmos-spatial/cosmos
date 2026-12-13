#![forbid(unsafe_code)]

use cosmos_api::{
    CancellationToken, ContourClosure::Open, DirectedContour, DirectedFragment, IntegerSign,
    LineProjectionFrame as Frame, WireIntersection, WireSet,
};

fn line(start: [i32; 2], end: [i32; 2]) -> DirectedFragment {
    DirectedFragment::Segment { start, end }
}

fn wire(edges: &[DirectedFragment]) -> WireSet {
    let contours: Vec<_> = edges.iter().map(|e| DirectedContour {
        closure: Open, fragments: core::slice::from_ref(e),
    }).collect();
    WireSet::from_directed_contours(&contours).unwrap()
}

fn mixed() -> WireIntersection {
    let row = wire(&[line([0, 4], [20, 4])]);
    let other = wire(&[
        line([8, 4], [2, 4]), line([12, 3], [12, 6]), line([18, 4], [18, 10]),
    ]);
    row.intersect_ordinary(&other).unwrap()
}

#[test]
fn common_span_crossing_and_terminal_point_all_survive_projection() {
    let pair = mixed();
    assert_eq!(pair.isolated_points().point_count(), 2);
    let axis = Frame::from_integers([0, 0], [1, 0]);
    let (out, cost) = pair.project_onto_line_with_cost(axis, CancellationToken::empty())
        .expect("整份线线普通交沿横轴的投影");
    assert_eq!(cost.projected_edge_count, 1);
    drop(pair);
    assert_eq!(out.interval_count(), 3);
    for (i, [a, b]) in [[2, 8], [12, 12], [18, 18]].into_iter().enumerate() {
        let item = out.interval(i).unwrap();
        assert_eq!(item.is_point, a == b);
        for (v, n) in [(item.start, a), (item.end, b)] {
            assert!(v.radical().is_none());
            assert!(matches!(v.center().sign(), IntegerSign::Positive));
            assert_eq!(v.center().numerator_limbs(), [n]);
            assert_eq!(v.center().denominator_limbs(), [1]);
        }
    }
}

use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, ErrorCode, ErrorStage, LineProjection,
    QuadraticBranch, Region,
};

fn ranges(proj: &LineProjection) -> Vec<[i64; 2]> {
    (0..proj.interval_count()).map(|i| {
        let item = proj.interval(i).unwrap();
        let pair = [item.start, item.end].map(|v| {
            assert!(v.radical().is_none());
            assert_eq!(v.center().denominator_limbs(), [1]);
            match (v.center().sign(), v.center().numerator_limbs()) {
                (IntegerSign::Zero, []) => 0,
                (IntegerSign::Positive, [a]) => i64::from(*a),
                (IntegerSign::Negative, [a]) => -i64::from(*a),
                _ => panic!("预期整值参数"),
            }
        });
        assert_eq!(pair[0] == pair[1], item.is_point);
        pair
    }).collect()
}

#[test]
fn coincident_point_images_and_a_normal_edge_make_just_one_parameter() {
    let pair = mixed();
    let vertical = Frame::from_integers([0, 6], [0, -1]);
    let (points, cost) = vertical.project_wire_points_with_cost(
        pair.isolated_points(), CancellationToken::empty(),
    ).unwrap();
    assert_eq!(cost.projected_edge_count, 0);
    let all = pair.project_onto_line(vertical).unwrap();
    let edge = pair.curves().project_onto_line(vertical).unwrap();
    drop(pair);
    for value in [points, all, edge] { assert_eq!(ranges(&value), [[2, 2]]); }
}

#[test]
fn wire_material_contact_is_absorbed_inside_a_span_or_kept_as_a_separate_point() {
    let region = Region::rectangle([0, 0], [10, 10]).unwrap();
    let result = wire(&[
        line([1, 4], [9, 4]), line([6, 10], [6, 17]), line([10, -4], [10, 0]),
    ]).intersect_region_ordinary(&region).unwrap();
    let frame = Frame::from_integers([10, 0], [-1, 0]);
    assert_eq!(ranges(&frame.project_wire_points(result.isolated_points()).unwrap()), [[0, 0], [4, 4]]);
    assert_eq!(ranges(&result.project_onto_line(frame).unwrap()), [[0, 0], [1, 9]]);
    let y = Frame::from_integers([0, 0], [0, 1]);
    assert_eq!(ranges(&result.project_onto_line(y).unwrap()), [[0, 0], [4, 4], [10, 10]]);
}

fn arc(a: [i32; 2], b: [i32; 2]) -> DirectedFragment {
    DirectedFragment::Arc { start: a, end: b, center: [0, 0], direction: Counterclockwise }
}

#[test]
fn common_arc_keeps_the_extremum_within_its_angular_domain() {
    let curve = wire(&[arc([5, 0], [0, 5])]);
    let other = wire(&[arc([5, 0], [-5, 0])]);
    let result = curve.intersect_ordinary(&other).unwrap();
    let projected = result.project_onto_line(Frame::from_integers([0, 0], [1, 1])).unwrap();
    assert_eq!(projected.interval_count(), 1);
    let span = projected.interval(0).unwrap();
    assert!(!span.is_point);
    assert_eq!(span.start.center().numerator_limbs(), [5]);
    assert_eq!(span.start.center().denominator_limbs(), [2]);
    assert!(span.start.radical().is_none());
    let (sign, root) = span.end.radical().unwrap();
    assert!(matches!(sign, QuadraticBranch::Positive));
    assert!(matches!(span.end.center().sign(), IntegerSign::Zero));
    assert_eq!(root.numerator_limbs(), [25]);
    assert_eq!(root.denominator_limbs(), [2]);
}

#[test]
fn two_quadratic_crossings_project_with_both_branches_or_cancel_exactly() {
    let circle = wire(&[arc([5, 0], [-5, 0]), arc([-5, 0], [5, 0])]);
    let chord = wire(&[line([-5, -5], [5, 5])]);
    let result = chord.intersect_ordinary(&circle).unwrap();
    assert_eq!(result.isolated_points().point_count(), 2);
    assert!(result.curves().is_empty());
    let normal = Frame::from_integers([0, 0], [1, -1]);
    assert_eq!(ranges(&result.project_onto_line(normal).unwrap()), [[0, 0]]);
    let oblique = Frame::from_integers([0, 0], [2, 1]);
    for value in [oblique.project_wire_points(result.isolated_points()).unwrap(),
                  result.project_onto_line(oblique).unwrap()] {
        assert_eq!(value.interval_count(), 2);
        for i in 0..2 {
            let item = value.interval(i).unwrap();
            assert!(item.is_point);
            for x in [item.start, item.end] {
                assert!(matches!(x.center().sign(), IntegerSign::Zero));
                let (branch, b) = x.radical().unwrap();
                assert_eq!(matches!(branch, QuadraticBranch::Positive), i == 1);
                assert_eq!(b.numerator_limbs(), [9]);
                assert_eq!(b.denominator_limbs(), [2]);
            }
        }
    }
}

#[test]
fn empty_wire_intersection_checks_the_frame_and_does_not_hide_cancellation() {
    let pair = wire(&[line([0, 0], [4, 0])]).intersect_ordinary(&wire(&[line([0, 1], [4, 1])])).unwrap();
    let frame = Frame::from_integers([-7, 0], [1, 0]);
    for value in [pair.project_onto_line(frame).unwrap(), frame.project_wire_points(pair.isolated_points()).unwrap()] {
        assert!(value.is_empty());
        assert_eq!(value.frame().unwrap().origin[0].numerator_limbs(), [7]);
    }
    let bad = Frame::from_integers([0, 0], [0, 0]);
    assert_eq!(pair.project_onto_line(bad).err().unwrap().code, ErrorCode::ContractMismatch);
    let state = CancellationState::new();
    state.request_cancel();
    for err in [bad.project_wire_points_with_cancel(pair.isolated_points(), state.token()).err().unwrap(),
                pair.project_onto_line_with_cancel(bad, state.token()).err().unwrap()] {
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    }
}
