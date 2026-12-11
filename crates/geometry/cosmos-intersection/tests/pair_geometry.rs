#[allow(dead_code, unused_imports)]
mod pair_support;

use cosmos_intersection::{FragmentIntersectionComponent as Component, FragmentIntersectionPoint};
use pair_support::{
    CCW, CW,
    Kind::{Arc, Line},
    assert_point, constructed_points, fragments, p, q, r, with_intersection,
};

#[test]
fn cramer_crossing_and_closed_boundaries() {
    // x=1/2 与 x+y=2 交于 (1/2,3/2)。两坐标非零且不同，分别约束两个子式。
    let carriers = [(1, 1), (0, 1), (-1, 2), (1, 1), (1, 1), (-2, 1)];
    let point = [r(1, 2), r(3, 2)];
    let top = [r(1, 2), r(2, 1)];
    let bottom = [r(1, 2), r(-2, 1)];
    for (endpoints, expected) in [
        ([top, bottom, p(0, 2), p(1, 1)], &[point][..]),
        ([top, point, p(0, 2), point], &[point][..]),
        ([top, bottom, p(1, 1), p(2, 0)], &[][..]),
        ([top, [r(1, 2), r(7, 4)], p(0, 2), p(1, 1)], &[][..]),
    ] {
        fragments(carriers, endpoints, [Line; 2], |args| {
            with_intersection(args, |result| constructed_points(result, expected));
        });
    }
}

#[test]
fn negative_rescaling_and_both_parallel_minors() {
    // y=0 与 -3/4 y=0 是同线，重叠保留正确维度及原始端点。
    let same = [(0, 1), (1, 1), (0, 1), (0, 1), (-3, 4), (0, 1)];
    fragments(
        same,
        [p(3, 0), p(-1, 0), p(2, 0), p(4, 0)],
        [Line; 2],
        |args| {
            with_intersection(args, |result| {
                assert_eq!(result.len(), 1);
                let Some(Component::Segment(segment)) = result.get(0) else {
                    panic!("重标度后仍应取得闭线段");
                };
                let [a, b] = segment.endpoints();
                assert_point(a, p(2, 0));
                assert_point(b, p(3, 0));
            });
        },
    );
    fragments(
        same,
        [p(3, 0), p(-1, 0), p(3, 0), p(4, 0)],
        [Line; 2],
        |args| {
            with_intersection(args, |result| {
                assert_eq!(result.len(), 1);
                let Some(Component::Point(FragmentIntersectionPoint::Input(point))) = result.get(0)
                else {
                    panic!("同线仅共端点应借输入点");
                };
                assert_point(point, p(3, 0));
            });
        },
    );
    let horizontal = [(0, 1), (1, 1), (0, 1), (0, 1), (2, 1), (-2, 1)];
    let vertical = [(1, 1), (0, 1), (0, 1), (2, 1), (0, 1), (-2, 1)];
    for (carriers, endpoints) in [
        (horizontal, [p(-1, 0), p(1, 0), p(-1, 1), p(1, 1)]),
        (vertical, [p(0, -1), p(0, 1), p(1, -1), p(1, 1)]),
    ] {
        fragments(carriers, endpoints, [Line; 2], |args| {
            with_intersection(args, |result| assert!(result.is_empty()));
        });
    }
}

#[test]
fn nonzero_radical_axis_and_each_arc_uses_its_own_center() {
    // 等半径圆心 (0,0)/(0,6)，根轴 y=3。上、下闭半圆均含两个根 (±4,3)。
    let circles = [(0, 1), (0, 1), (25, 1), (0, 1), (6, 1), (25, 1)];
    let endpoints = [p(5, 0), p(-5, 0), p(-5, 6), p(5, 6)];
    fragments(circles, endpoints, [Arc(CCW); 2], |args| {
        with_intersection(args, |result| {
            constructed_points(result, &[p(-4, 3), p(4, 3)])
        });
    });
    // 翻转第二段支撑后，两个载体交点都不属于它。
    fragments(circles, endpoints, [Arc(CCW), Arc(CW)], |args| {
        with_intersection(args, |result| assert!(result.is_empty()));
    });
    // 右上四分之一圆只含 x>0 的一个交点。
    let clipped = [p(5, 0), p(0, 5), p(-5, 6), p(5, 6)];
    fragments(circles, clipped, [Arc(CCW); 2], |args| {
        with_intersection(args, |result| constructed_points(result, &[p(4, 3)]));
    });
}

#[test]
fn tangent_disjoint_and_concentric_circles() {
    let a = [(0, 1), (0, 1), (25, 1)];
    for (second_circle, ends, expected) in [
        (
            [(10, 1), (0, 1), (25, 1)],
            [p(15, 0), p(5, 0)],
            &[p(5, 0)][..],
        ),
        ([(11, 1), (0, 1), (25, 1)], [p(16, 0), p(6, 0)], &[][..]),
        ([(0, 1), (0, 1), (16, 1)], [p(4, 0), p(-4, 0)], &[][..]),
    ] {
        fragments(
            [a, second_circle].concat().try_into().unwrap(),
            [p(5, 0), p(-5, 0), ends[0], ends[1]],
            [Arc(CCW); 2],
            |args| {
                with_intersection(args, |result| constructed_points(result, expected));
            },
        );
    }
}

#[test]
fn mixed_and_circle_pairs_agree_with_independent_shared_radical_points() {
    // 单位圆与中心 (1,−1)、ρ=3 的圆相减得 y=x，手算交点为同号 ±√(1/2)。
    let radical = |positive| q((0, 1), positive, (1, 2));
    let expected = [[radical(false); 2], [radical(true); 2]];
    let a = [p(1, 0), p(0, -1)];
    let mixed = [(0, 1), (0, 1), (1, 1), (1, 1), (-1, 1), (0, 1)];
    fragments(
        mixed,
        [a[0], a[1], p(-1, -1), p(1, 1)],
        [Arc(CCW), Line],
        |args| {
            with_intersection(args, |result| constructed_points(result, &expected));
        },
    );
    let circles = [(0, 1), (0, 1), (1, 1), (1, 1), (-1, 1), (3, 1)];
    let b = [
        [q((1, 1), true, (3, 1)), r(-1, 1)],
        [r(1, 1), q((-1, 1), false, (3, 1))],
    ];
    fragments(circles, [a[0], a[1], b[0], b[1]], [Arc(CCW); 2], |args| {
        with_intersection(args, |result| constructed_points(result, &expected));
    });
}

#[test]
fn same_circle_returns_arc_and_isolated_input_endpoint() {
    let same = [(0, 1), (0, 1), (1, 1), (0, 1), (0, 1), (1, 1)];
    // R→D CCW 与 R→L CW，交为 L→D 的 CCW 弧加孤立 R。
    fragments(
        same,
        [p(1, 0), p(0, -1), p(1, 0), p(-1, 0)],
        [Arc(CCW), Arc(CW)],
        |args| {
            with_intersection(args, |result| {
                assert_eq!(result.len(), 2);
                let (mut point_count, mut arc_count) = (0, 0);
                for i in 0..result.len() {
                    match result.get(i).unwrap() {
                        Component::Point(FragmentIntersectionPoint::Input(point)) => {
                            assert_point(point, p(1, 0));
                            point_count += 1;
                        }
                        Component::Arc(arc) => {
                            let [a, b] = arc.endpoints();
                            assert_point(a, p(-1, 0));
                            assert_point(b, p(0, -1));
                            assert!(matches!(
                                arc.direction(),
                                cosmos_intersection::ArcDirection::Counterclockwise
                            ));
                            arc_count += 1;
                        }
                        _ => panic!("同圆重叠应保留弧和端点两种分量"),
                    }
                }
                assert_eq!((point_count, arc_count), (1, 1));
            });
        },
    );
}
