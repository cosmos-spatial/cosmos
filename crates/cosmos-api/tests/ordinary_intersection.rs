//! 公开 SDK 的普通交、区域关系和释放后精确读取。
#![forbid(unsafe_code)]

use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, DirectedFragment, ErrorCode,
    IntegerSign, OrdinaryIntersection, QuadraticBranch, Region, RegionGeometry,
    RegionIntersectionDimension::{self, Area, Curve, Empty, Point}, RegionPoint, RegionRational,
    difference, intersect, intersect_ordinary, intersect_ordinary_with_cancel, intersection_dimension,
    intersection_dimension_with_cancel, intersects, intersects_with_cancel, touches, touches_with_cancel, unite,
};

type XY = [i32; 2];

fn rectangle(lower: XY, upper: XY) -> Region {
    Region::rectangle(lower, upper).unwrap()
}

fn disk(x: i32, y: i32, radius: i32) -> Region {
    let ends = [[x - radius, y], [x + radius, y]];
    let boundary = [ends, [ends[1], ends[0]]].map(|[start, end]| DirectedFragment::Arc {
        start, end, center: [x, y], direction: Counterclockwise,
    });
    Region::from_directed_boundaries(&[&boundary]).unwrap()
}

fn integer(value: RegionRational<'_>) -> i32 {
    assert_eq!(value.denominator_limbs(), [1]);
    match (value.sign(), value.numerator_limbs()) {
        (IntegerSign::Zero, []) => 0,
        (IntegerSign::Positive, &[word]) => i32::try_from(word).unwrap(),
        (IntegerSign::Negative, &[word]) => -i32::try_from(word).unwrap(),
        _ => panic!("应为有界整纳米坐标"),
    }
}

fn integer_point(p: RegionPoint<'_>) -> XY {
    p.0.map(|coordinate| {
        assert!(coordinate.radical().is_none());
        integer(coordinate.center())
    })
}

fn assert_relations(a: &Region, b: &Region, expected: RegionIntersectionDimension) {
    assert_eq!(intersection_dimension(a, b).unwrap(), expected);
    assert_eq!(intersects(a, b).unwrap(), expected != Empty);
    assert_eq!(touches(a, b).unwrap(), matches!(expected, Point | Curve));
}

fn assert_linear_result(result: &OrdinaryIntersection, area: &[XY], lines: &[[XY; 2]], points: &[XY]) {
    let region = result.area();
    assert_eq!(region.walk_count(), usize::from(!area.is_empty()));
    let ordered = |mut end: [XY; 2]| { end.sort_unstable(); end };
    let mut actual_area: Vec<_> = (0..region.edge_count()).map(|i| {
        let edge = region.edge(i).unwrap();
        assert!(matches!(edge.geometry, RegionGeometry::Segment { .. }));
        ordered(edge.endpoints.map(|id| integer_point(region.point(id).unwrap())))
    }).collect();
    let mut expected_area: Vec<_> = area.iter().zip(area.iter().cycle().skip(1))
        .map(|(&a, &b)| ordered([a, b])).collect();
    actual_area.sort_unstable();
    expected_area.sort_unstable();
    assert_eq!(actual_area, expected_area);

    let curves = result.contact_curves();
    let mut actual_lines: Vec<_> = (0..curves.curve_count()).map(|i| {
        let curve = curves.curve(i).unwrap();
        assert!(matches!(curve.geometry, RegionGeometry::Segment { .. }));
        let ends = curve.endpoints.map(integer_point);
        assert!(ends[0] < ends[1]);
        ends
    }).collect();
    let mut expected_lines: Vec<_> = lines.iter().copied().map(ordered).collect();
    actual_lines.sort_unstable();
    expected_lines.sort_unstable();
    assert_eq!(actual_lines, expected_lines);
    assert!(curves.curve(lines.len()).is_none());

    let contacts = result.isolated_points();
    let actual: Vec<_> = (0..contacts.point_count())
        .map(|i| integer_point(contacts.point(i).unwrap())).collect();
    assert_eq!(actual, points);
    assert!(contacts.point(points.len()).is_none());

    let dimension = if !area.is_empty() { Area } else if !lines.is_empty() { Curve }
        else if !points.is_empty() { Point } else { Empty };
    assert_eq!(result.dimension(), dimension);
    assert_eq!(result.is_empty(), dimension == Empty);
}

#[test]
fn empty_disjoint_identical_and_cancelled_queries() {
    let empty = Region::from_directed_boundaries(&[]).unwrap();
    let area = rectangle([0, 0], [4, 4]);
    let apart = rectangle([5, 4], [6, 6]);
    for (a, b) in [(&empty, &empty), (&area, &empty), (&empty, &area), (&area, &apart)] {
        let common = intersect_ordinary(a, b).unwrap();
        assert_linear_result(&common, &[], &[], &[]);
        assert_eq!(common.area().component_count(), 1);
        assert_relations(a, b, Empty);
    }
    let expected = [[0, 0], [4, 0], [4, 4], [0, 4]];
    assert_linear_result(&intersect_ordinary(&area, &area).unwrap(), &expected, &[], &[]);
    assert_relations(&area, &area, Area);

    let cancellation = CancellationState::new();
    cancellation.request_cancel();
    let token = cancellation.token();
    assert_eq!(intersect_ordinary_with_cancel(&area, &empty, token).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(intersection_dimension_with_cancel(&area, &empty, token).unwrap_err().code, ErrorCode::Cancelled);
    assert_eq!(intersects_with_cancel(&area, &empty, token).unwrap_err().code, ErrorCode::Cancelled);
    assert_eq!(touches_with_cancel(&area, &empty, token).unwrap_err().code, ErrorCode::Cancelled);
}

fn quadratic_end(point: RegionPoint<'_>, negative: bool) {
    let [x, y] = point.0;
    assert_eq!(integer(x.center()), 1);
    assert!(x.radical().is_none());
    assert_eq!(integer(y.center()), 0);
    let (branch, radicand) = y.radical().unwrap();
    assert_eq!(negative, matches!(branch, QuadraticBranch::Negative));
    assert_eq!(integer(radicand), 3);
}

#[test]
fn two_quadratic_isolated_points_survive_input_and_sibling_drop() {
    let (_, _, points) = {
        let a = disk(0, 0, 2);
        let b = disk(2, 0, 2);
        let lens = intersect(&a, &b).unwrap();
        let outside = difference(&rectangle([-3, -3], [5, 3]), &unite(&a, &b).unwrap()).unwrap();
        assert_relations(&lens, &outside, Point);
        let result = intersect_ordinary(&lens, &outside).unwrap();
        assert_eq!(result.dimension(), Point);
        assert!(result.area().is_empty());
        assert_eq!(result.contact_curves().curve_count(), 0);
        result.into_parts()
    };
    assert_eq!(points.point_count(), 2);
    quadratic_end(points.point(0).unwrap(), true);
    quadratic_end(points.point(1).unwrap(), false);
}

#[test]
fn arc_outputs_keep_orientation_and_quadratic_endpoints() {
    let curves = {
        let disk = disk(0, 0, 2);
        let bounds = rectangle([1, -3], [3, 3]);
        let cap = intersect(&disk, &bounds).unwrap();
        let remainder = difference(&bounds, &disk).unwrap();
        let result = intersect_ordinary(&cap, &remainder).unwrap();
        assert_eq!(result.dimension(), Curve);
        assert!(result.area().is_empty());
        assert_eq!(result.isolated_points().point_count(), 0);
        result.into_parts().1
    };
    assert_eq!(curves.curve_count(), 1);
    let arc = curves.curve(0).unwrap();
    let RegionGeometry::Arc { h, k, radius_squared, direction: Counterclockwise } = arc.geometry
        else { panic!("应为逆时针圆弧") };
    assert_eq!([h, k, radius_squared].map(integer), [0, 0, 4]);
    quadratic_end(arc.endpoints[0], true);
    quadratic_end(arc.endpoints[1], false);
}

#[test]
fn filled_hole_yields_two_complementary_semicircles() {
    let outer = disk(0, 0, 4);
    let disk = disk(0, 0, 2);
    let ring = difference(&outer, &disk).unwrap();
    let result = intersect_ordinary(&ring, &disk).unwrap();
    assert_eq!(result.dimension(), Curve);
    assert!(result.area().is_empty());
    assert_eq!(result.isolated_points().point_count(), 0);
    let curves = result.contact_curves();
    assert_eq!(curves.curve_count(), 2);
    let mut endpoints = [0, 1].map(|i| {
        let arc = curves.curve(i).unwrap();
        let RegionGeometry::Arc { h, k, radius_squared, direction: Counterclockwise } = arc.geometry
            else { panic!("应为逆时针半圆") };
        assert_eq!([h, k, radius_squared].map(integer), [0, 0, 4]);
        arc.endpoints.map(integer_point)
    });
    endpoints.sort_unstable();
    assert_eq!(endpoints, [[[-2, 0], [2, 0]], [[2, 0], [-2, 0]]]);
}
