#![forbid(unsafe_code)]

use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, CancellationToken, ContourClosure::Open,
    DirectedContour, DirectedFragment::{self, Arc, Segment}, Disk, ErrorCode, ErrorStage, IntegerSign,
    LineProjection, LineProjectionFrame as Frame, Point, ProjectionRational, QuadraticBranch, RawPoint32,
    Region, RegionCoordinate, RegionRational, WireSet, difference, intersect, unite, union_disks,
};

fn disk(x: i32, y: i32, radius: u32) -> Region {
    let center = Point::try_from_i32(RawPoint32::new(x, y)).unwrap();
    union_disks(&[Disk { center, diameter_nm: radius * 2 }]).unwrap()
}

fn wire(sources: &[DirectedFragment]) -> WireSet {
    let contours: Vec<_> = sources.iter().map(|fragment| DirectedContour {
        closure: Open, fragments: std::slice::from_ref(fragment),
    }).collect();
    WireSet::from_directed_contours(&contours).unwrap()
}

fn line(start: [i32; 2], end: [i32; 2]) -> DirectedFragment { Segment { start, end } }

type Ratio = (i128, u128);
type Value = (Ratio, Option<(bool, Ratio)>);

fn rational(value: RegionRational<'_>) -> Ratio {
    let magnitude = |words: &[u32]| {
        assert!(words.len() <= 4, "测试参考值使用定宽幅值");
        words.iter().rev().fold(0u128, |n, &word| (n << 32) | u128::from(word))
    };
    let n = i128::try_from(magnitude(value.numerator_limbs())).unwrap();
    let n = if matches!(value.sign(), IntegerSign::Negative) { -n } else { n };
    (n, magnitude(value.denominator_limbs()))
}

fn scalar(value: RegionCoordinate<'_>) -> Value {
    (rational(value.center()), value.radical().map(|(branch, root)| {
        (matches!(branch, QuadraticBranch::Positive), rational(root))
    }))
}

fn intervals(output: &LineProjection) -> Vec<(Value, Value, bool)> {
    let count = output.interval_count();
    assert!(output.interval(count).is_none());
    (0..count).map(|i| {
        let span = output.interval(i).unwrap();
        (scalar(span.start), scalar(span.end), span.is_point)
    }).collect()
}

fn q(n: i128, d: u128) -> Value { ((n, d), None) }
fn r(c: Ratio, positive: bool, squared: Ratio) -> Value { (c, Some((positive, squared))) }

#[test]
fn frozen_parameter_is_relative_to_the_supplied_anchor() {
    let w = wire(&[line([5, 0], [5, 4])]);
    let projection = w.project_onto_line(Frame::from_integers([3, 0], [2, 0])).unwrap();
    assert_eq!(intervals(&projection), [(q(1, 1), q(1, 1), true)]);
}

#[test]
fn integer_segment_both_real_endpoints_supply_extrema() {
    let w = wire(&[line([2, 1], [5, 3])]);
    let projection = w.project_onto_line(Frame::from_integers([0, 0], [1, 0])).unwrap();
    assert_eq!(intervals(&projection), [(q(2, 1), q(5, 1), false)]);
}

#[test]
fn negative_left_extent_survives_equal_right_boundaries() {
    let w = wire(&[line([-5, 0], [5, 0]), line([-2, 10], [5, 10])]);
    let projection = w.project_onto_line(Frame::from_integers([0, 0], [1, 0])).unwrap();
    assert_eq!(intervals(&projection), [(q(-5, 1), q(5, 1), false)]);
}

#[test]
fn quadratic_public_chord_collapses_or_projects_to_true_ends() {
    // 用圆盘裁出 y=x 和 y=2x 上的弦，核对垂直投影的单点和斜向投影的精确端点。
    let circle = disk(0, 0, 2);
    let chord = wire(&[line([-4, -4], [4, 4])]).intersect_region(&circle).unwrap();
    assert_eq!(chord.edge_count(), 1);
    let point = chord.project_onto_line(Frame::from_integers([0, 0], [1, -1])).unwrap();
    assert_eq!(intervals(&point), [(q(0, 1), q(0, 1), true)]);
    let along = chord.project_onto_line(Frame::from_integers([0, 0], [1, 1])).unwrap();
    assert_eq!(intervals(&along), [(r((0, 1), false, (2, 1)), r((0, 1), true, (2, 1)), false)]);
    let chord = wire(&[line([-4, -8], [4, 8])]).intersect_region(&circle).unwrap();
    let point = chord.project_onto_line(Frame::from_integers([0, 0], [2, -1])).unwrap();
    assert_eq!(intervals(&point), [(q(0, 1), q(0, 1), true)]);
    let oblique = chord.project_onto_line(Frame::from_integers([0, 0], [3, 4])).unwrap();
    assert_eq!(intervals(&oblique), [(r((0, 1), false, (484, 3125)), r((0, 1), true, (484, 3125)), false)]);
}

#[test]
fn real_arc_sector_and_reversed_scaled_translated_frame() {
    let upper = Arc { start: [5, 0], end: [-5, 0], center: [0, 0], direction: Counterclockwise };
    let chord = line([-5, 0], [5, 0]);
    let w = wire(&[upper]);
    let area = Region::from_directed_boundaries(&[&[upper, chord]]).unwrap();
    let frame = Frame::from_integers([0, 0], [1, 1]);
    let expected = [(q(-5, 2), r((0, 1), true, (25, 2)), false)];
    assert_eq!(intervals(&w.project_onto_line(frame).unwrap()), expected);
    assert_eq!(intervals(&area.project_onto_line(frame).unwrap()), expected);
    let opposite = area.project_onto_line(Frame::from_integers([3, 3], [-2, -2])).unwrap();
    assert_eq!(intervals(&opposite), [(r((3, 2), false, (25, 8)), q(11, 4), false)]);

    // 分数方向强制逐片走任意位长的角域与二次域求值。
    let zero = ProjectionRational { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] };
    let half = ProjectionRational { sign: IntegerSign::Positive, numerator: &[1], denominator: &[2] };
    let fractional = area.project_onto_line(Frame::from_limbs([zero; 2], [half; 2])).unwrap();
    assert_eq!(intervals(&fractional), [(q(-5, 1), r((0, 1), true, (50, 1)), false)]);

    // 双圆透镜的真实闭片有二次端点。沿纵向极值仅来自两端交点，整圆驻点在片外。
    let lens = intersect(&disk(0, 0, 2), &disk(2, 0, 2)).unwrap();
    let vertical = lens.project_onto_line(Frame::from_integers([0, 0], [0, 1])).unwrap();
    assert_eq!(intervals(&vertical), [(r((0, 1), false, (3, 1)), r((0, 1), true, (3, 1)), false)]);
    let oblique = lens.project_onto_line(frame).unwrap();
    assert_eq!(intervals(&oblique), [(r((1, 1), false, (2, 1)), r((0, 1), true, (2, 1)), false)]);
}

#[test]
fn exterior_is_by_edge_with_tangent_hole_inner_island_and_gap() {
    let exterior = difference(&disk(0, 0, 6), &disk(3, 0, 3)).unwrap();
    let area = unite(&unite(&exterior, &disk(3, 0, 1)).unwrap(), &disk(12, 0, 1)).unwrap();
    let (actual, cost) = area.project_onto_line_with_cost(Frame::from_integers([0, 0], [1, 0]), CancellationToken::empty()).unwrap();
    assert!(cost.projected_edge_count < area.edge_count());
    assert_eq!(cost.projected_edge_count, area.component(0).unwrap().member_count());
    assert_eq!(intervals(&actual), [(q(-6, 1), q(6, 1), false), (q(11, 1), q(13, 1), false)]);
    let cut = wire(&[line([6, -8], [6, 8])]).intersect_region_ordinary(&area).unwrap();
    assert!(cut.curves().is_empty());
    assert_eq!(cut.isolated_points().point_count(), 1);
}

#[test]
fn wide_frame_freezes_full_owned_limbs_and_cancellation_precedes_input_validation() {
    let result = {
        let huge = vec![0, 0, 0, 0, 0, 1];
        let zero = ProjectionRational { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] };
        let tiny = ProjectionRational { sign: IntegerSign::Positive, numerator: &[1], denominator: &huge };
        let dx = ProjectionRational { sign: IntegerSign::Positive, numerator: &huge, denominator: &[1] };
        let frame = Frame::from_limbs([tiny, zero], [dx, zero]);
        wire(&[line([0, 0], [3, 9])]).project_onto_line(frame).unwrap()
    };
    let frame = result.frame().unwrap();
    assert_eq!(frame.origin[0].denominator_limbs(), &[0, 0, 0, 0, 0, 1]);
    assert_eq!(frame.direction[0].numerator_limbs(), &[0, 0, 0, 0, 0, 1]);
    let span = result.interval(0).unwrap();
    let denominator = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
    assert!(matches!(span.start.center().sign(), IntegerSign::Negative));
    assert_eq!(span.start.center().numerator_limbs(), &[1]);
    assert_eq!(span.start.center().denominator_limbs(), &denominator);
    assert!(matches!(span.end.center().sign(), IntegerSign::Positive));
    assert_eq!(span.end.center().numerator_limbs(), &[u32::MAX, u32::MAX, u32::MAX, u32::MAX, u32::MAX, 2]);
    assert_eq!(span.end.center().denominator_limbs(), &denominator);

    let empty = Region::from_directed_boundaries(&[]).unwrap();
    assert!(empty.project_onto_line(Frame::from_integers([2, 3], [1, -2])).unwrap().is_empty());
    assert!(wire(&[]).project_onto_line(Frame::from_integers([2, 3], [1, -2])).unwrap().is_empty());
    let invalid = Frame::from_integers([0, 0], [0, 0]);
    let error = empty.project_onto_line(invalid).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::ContractMismatch, Some(ErrorStage::InputValidation)));
    let canceled = CancellationState::new();
    canceled.request_cancel();
    let error = empty.project_onto_line_with_cancel(invalid, canceled.token()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
    let malformed = ProjectionRational { sign: IntegerSign::Positive, numerator: &[2], denominator: &[2] };
    let zero = ProjectionRational { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] };
    let error = empty.project_onto_line(Frame::from_limbs([zero; 2], [malformed, zero])).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::ContractMismatch, Some(ErrorStage::InputValidation)));
}
