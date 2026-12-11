use super::{Difference, Intersection, TOKEN, Union, check_budget_and_cancellation, circle, rect, release};
use crate::{
    MaterialBooleanOperation::SymmetricDifference, PublishedRegion, PublishedRegionGeometry,
    RegionRational, boolean_published_regions,
};
use crate::event_merge_support::{line_points, r};
use cosmos_intersection::ArcDirection::{Clockwise, Counterclockwise};
use cosmos_numeric::{IntegerSign, QuadraticBranch};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole, Interior};
use core::mem::discriminant;

type Scalar = ((i64, u32), Option<(i8, (i64, u32))>);
type Point = [Scalar; 2];

const fn exact(value: i64) -> Scalar { ((value, 1), None) }
const fn root3(center: i64, sign: i8) -> Scalar { ((center, 1), Some((sign, (3, 1)))) }

fn rational(value: RegionRational<'_>) -> (i64, u32) {
    let magnitude = match value.numerator_limbs() {
        [] => 0,
        &[word] => i64::from(word),
        _ => panic!("预期最多一字的测试分子"),
    };
    let numerator = match value.sign() {
        IntegerSign::Negative => -magnitude,
        IntegerSign::Positive => magnitude,
        IntegerSign::Zero => {
            assert_eq!(magnitude, 0);
            0
        }
    };
    let &[denominator] = value.denominator_limbs() else { panic!("预期一字分母") };
    (numerator, denominator)
}

fn point(region: &PublishedRegion, index: usize) -> Point {
    region.point(index).unwrap().0.map(|coordinate| {
        let root = coordinate.radical().map(|(branch, value)| {
            let sign = match branch {
                QuadraticBranch::Negative => -1,
                QuadraticBranch::Positive => 1,
            };
            (sign, rational(value))
        });
        (rational(coordinate.center()), root)
    })
}

fn edge_between(
    region: &PublishedRegion, start: Point, end: Point,
    geometry_matches: impl Fn(PublishedRegionGeometry<'_>) -> bool,
) {
    let matches = (0..region.edge_count()).filter_map(|id| region.edge(id)).filter(|edge| {
        edge.endpoints.map(|id| point(region, id)) == [start, end] && geometry_matches(edge.geometry)
    });
    assert_eq!(matches.count(), 1, "预期恰有一条从 {start:?} 到 {end:?} 的具名载体有向边");
}

fn disk_arc(region: &PublishedRegion, center: i64, ccw: bool, start: Point, end: Point) {
    edge_between(region, start, end, |geometry| {
        let PublishedRegionGeometry::Arc { h, k, radius_squared, direction } = geometry else {
            return false;
        };
        let expected_direction = if ccw { Counterclockwise } else { Clockwise };
        [rational(h), rational(k), rational(radius_squared)] == [(center, 1), (0, 1), (4, 1)]
            && discriminant(&direction) == discriminant(&expected_direction)
    });
}

fn axis_edge(region: &PublishedRegion, axis: usize, at: i64, start: Point, end: Point) {
    edge_between(region, start, end, |geometry| {
        let PublishedRegionGeometry::Segment { a, b, c } = geometry else { return false; };
        let [weight, zero] = [a, b].map(rational).map(|(n, d)| (n, i64::from(d)));
        let (weight, zero) = if axis == 0 { (weight, zero) } else { (zero, weight) };
        let (cn, cd) = rational(c);
        weight.0 != 0 && zero.0 == 0 && weight.0 * at * i64::from(cd) + cn * weight.1 == 0
    });
}

fn measure(region: &PublishedRegion, points: usize, edges: usize, walks: usize, components: usize) {
    assert_eq!((region.point_count(), region.edge_count(), region.walk_count(), region.component_count()),
        (points, edges, walks, components));
}

#[test]
fn lens_keeps_both_irrational_endpoints() {
    let a = release(circle(0, 2, Counterclockwise));
    let b = release(circle(2, 2, Counterclockwise));
    let bottom = [exact(1), root3(0, -1)];
    let top = [exact(1), root3(0, 1)];
    let lens = boolean_published_regions(&a, &b, Intersection, TOKEN).unwrap();
    measure(&lens, 2, 2, 1, 2);
    disk_arc(&lens, 0, true, bottom, top);
    disk_arc(&lens, 2, true, top, bottom);

    let union = boolean_published_regions(&a, &b, Union, TOKEN).unwrap();
    measure(&union, 2, 2, 1, 2);
    disk_arc(&union, 0, true, top, bottom);
    disk_arc(&union, 2, true, bottom, top);

    let difference = boolean_published_regions(&a, &b, Difference, TOKEN).unwrap();
    measure(&difference, 2, 2, 1, 2);
    disk_arc(&difference, 0, true, top, bottom);
    disk_arc(&difference, 2, false, bottom, top);
}

#[test]
fn symmetric_difference_keeps_both_crescents_and_the_exact_lens_hole() {
    let b = release(circle(2, 2, Counterclockwise));
    let bottom = [exact(1), root3(0, -1)];
    let top = [exact(1), root3(0, 1)];
    let result = {
        let a = release(circle(0, 2, Counterclockwise));
        boolean_published_regions(&a, &b, SymmetricDifference, TOKEN).unwrap()
    };
    // 结果边界覆盖两个完整圆周，各自保留左右极值锚点，即使有向弧分属不同游走。
    measure(&result, 6, 8, 2, 4);
    for (center, ccw, start, extreme, end) in [
        (0, true, top, -2, bottom),
        (2, false, bottom, 0, top),
        (2, true, bottom, 4, top),
        (0, false, top, 2, bottom),
    ] {
        let anchor = [exact(extreme), exact(0)];
        disk_arc(&result, center, ccw, start, anchor);
        disk_arc(&result, center, ccw, anchor, end);
    }
    assert_ne!(result.walk(0).unwrap().left_component, result.walk(1).unwrap().left_component);
    for i in 0..result.walk_count() {
        let walk = result.walk(i).unwrap();
        assert_eq!(walk.edge_count(), 4);
        assert_eq!(result.component(walk.left_component).unwrap().kind, Interior);
        for (position, id) in walk.edges().enumerate() {
            let next = walk.edge((position + 1) % walk.edge_count()).unwrap();
            let edge = result.edge(id).unwrap();
            assert_eq!(edge.successor, next);
            assert_eq!(edge.endpoints[1], result.edge(next).unwrap().endpoints[0]);
            assert_eq!(edge.walk, i);
            assert_eq!(edge.left_component, walk.left_component);
            let clockwise = matches!(edge.geometry, PublishedRegionGeometry::Arc { direction: Clockwise, .. });
            let right = result.component(edge.right_component).unwrap();
            assert_eq!(right.kind, if clockwise { Hole } else { Exterior });
            assert!(right.members().any(|member| member == id));
            assert_eq!(right.member_count(), 4);
        }
    }

    // 右输入再次参与运算时，消去带二次端点的公共弧，恢复完整左圆。
    let recovered = boolean_published_regions(&result, &b, SymmetricDifference, TOKEN).unwrap();
    measure(&recovered, 2, 2, 1, 2);
    let left = [exact(-2), exact(0)];
    let right = [exact(2), exact(0)];
    disk_arc(&recovered, 0, true, left, right);
    disk_arc(&recovered, 0, true, right, left);
}

#[test]
fn chained_clipping_reuses_irrational_arc_and_line_endpoints() {
    let lens = {
        let a = release(circle(0, 2, Counterclockwise));
        let b = release(circle(2, 2, Counterclockwise));
        boolean_published_regions(&a, &b, Intersection, TOKEN).unwrap()
    };
    let cap = {
        let upper = release(rect(-1, 1, 3, 3));
        boolean_published_regions(&lens, &upper, Intersection, TOKEN).unwrap()
    };
    drop(lens);
    let [left, right, top] = [
        [root3(2, -1), exact(1)], [root3(0, 1), exact(1)], [exact(1), root3(0, 1)],
    ];
    measure(&cap, 3, 3, 1, 2);
    axis_edge(&cap, 1, 1, left, right);
    disk_arc(&cap, 0, true, right, top);
    disk_arc(&cap, 2, true, top, left);

    let result = {
        let right_half = release(rect(1, 0, 3, 3));
        boolean_published_regions(&cap, &right_half, Intersection, TOKEN).unwrap()
    };
    drop(cap);
    let middle = [exact(1), exact(1)];
    measure(&result, 3, 3, 1, 2);
    axis_edge(&result, 1, 1, middle, right);
    disk_arc(&result, 0, true, right, top);
    axis_edge(&result, 0, 1, top, middle);
}

#[test]
fn two_overlaps_of_long_arcs_on_the_same_circle_survive() {
    let (left, right) = {
        let disk = release(circle(0, 2, Counterclockwise));
        let left_box = release(rect(-3, -3, 1, 3));
        let right_box = release(rect(-1, -3, 3, 3));
        (
            boolean_published_regions(&disk, &left_box, Intersection, TOKEN).unwrap(),
            boolean_published_regions(&disk, &right_box, Intersection, TOKEN).unwrap(),
        )
    };
    measure(&left, 2, 2, 1, 2);
    measure(&right, 2, 2, 1, 2);
    let band = boolean_published_regions(&left, &right, Intersection, TOKEN).unwrap();
    measure(&band, 4, 4, 1, 2);
    let [lt, lb, rt, rb] = [
        [exact(-1), root3(0, 1)], [exact(-1), root3(0, -1)],
        [exact(1), root3(0, 1)], [exact(1), root3(0, -1)],
    ];
    disk_arc(&band, 0, true, rt, lt);
    axis_edge(&band, 0, -1, lt, lb);
    disk_arc(&band, 0, true, lb, rb);
    axis_edge(&band, 0, 1, rb, rt);
}

#[test]
fn tangency_and_coincident_clockwise_hole_have_exact_face_membership() {
    let disk = release(circle(0, 2, Counterclockwise));
    let tangent = release(circle(4, 2, Counterclockwise));
    let empty = boolean_published_regions(&disk, &tangent, Intersection, TOKEN).unwrap();
    measure(&empty, 0, 0, 0, 1);
    let union = boolean_published_regions(&disk, &tangent, Union, TOKEN).unwrap();
    measure(&union, 3, 4, 2, 3);
    assert_ne!(union.walk(0).unwrap().left_component, union.walk(1).unwrap().left_component);
    assert!((0..union.point_count()).any(|id| point(&union, id) == [exact(2), exact(0)]));

    let outer = release(circle(0, 4, Counterclockwise));
    let annulus = boolean_published_regions(&outer, &disk, Difference, TOKEN).unwrap();
    measure(&annulus, 4, 4, 2, 3);
    let kinds: Vec<_> = (0..annulus.component_count())
        .map(|id| annulus.component(id).unwrap().kind).collect();
    assert_eq!(kinds, [Exterior, Interior, Hole]);
    let left = [exact(-2), exact(0)];
    let right = [exact(2), exact(0)];
    disk_arc(&annulus, 0, false, left, right);
    disk_arc(&annulus, 0, false, right, left);
    for id in annulus.component(2).unwrap().members() {
        let edge = annulus.edge(id).unwrap();
        assert_eq!(edge.right_component, 2);
        assert!(matches!(edge.geometry, PublishedRegionGeometry::Arc { direction: Clockwise, .. }));
    }
    let contact = boolean_published_regions(&annulus, &disk, Intersection, TOKEN).unwrap();
    measure(&contact, 0, 0, 0, 1);
    let full = boolean_published_regions(&annulus, &disk, Union, TOKEN).unwrap();
    measure(&full, 2, 2, 1, 2);
    assert!((0..full.edge_count()).all(|id| {
        let edge = full.edge(id).unwrap();
        matches!(edge.geometry, PublishedRegionGeometry::Arc { radius_squared, direction: Counterclockwise, .. }
            if rational(radius_squared) == (16, 1))
    }));
}

#[test]
fn close_disconnected_circle_refines_and_releases_on_budget_or_cancel() {
    let d = 65_535;
    let corners = [
        [r(-1, d), r(-3, 1)], [r(5, 1), r(-3, 1)],
        [r(5, 1), r(3, 1)], [r(-1, d), r(3, 1)],
    ];
    let carriers = [[(0, 1), (1, 1), (3, 1)], [(1, 1), (0, 1), (-5, 1)],
        [(0, 1), (1, 1), (-3, 1)], [(1, 1), (0, 1), (1, d)]];
    let bounds = release(core::array::from_fn::<_, 4, _>(|i| {
        line_points(carriers[i], corners[i], corners[(i + 1) % 4])
    }));
    let disk = release(circle(2, 2, Counterclockwise));
    // 最左锚点到竖边距 1/65535，小于首档有理坐标的左侧窗宽 3·2^-17。
    let result = check_budget_and_cancellation(
        [&bounds, &disk], Intersection, super::super::LineArc,
    );
    measure(&result, 2, 2, 1, 2);
    let [left, right] = [[exact(0), exact(0)], [exact(4), exact(0)]];
    disk_arc(&result, 2, true, left, right);
    disk_arc(&result, 2, true, right, left);
}
