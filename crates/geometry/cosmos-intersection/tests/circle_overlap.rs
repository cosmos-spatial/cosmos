mod overlap_support;
use cosmos_foundation::CancellationToken;
use cosmos_intersection::*;
use overlap_support::{
    circle,
    segment::{
        common::{Input, assert_small},
        q, r,
    },
    with_points,
};

const CCW: ArcDirection = ArcDirection::Counterclockwise;
const CW: ArcDirection = ArcDirection::Clockwise;

// 只在测试中将四个轴点及各开间编码为八格；从起点逐格走到终点，独立于生产秩区间。
fn closed_walk(start: usize, end: usize, clockwise: bool) -> u8 {
    let mut p = 2 * start;
    let mut mask = 1 << p;
    while p != 2 * end {
        p = (p + if clockwise { 7 } else { 1 }) % 8;
        mask |= 1 << p;
    }
    mask
}
fn components(mask: u8) -> Vec<u8> {
    assert_ne!(mask, 255);
    let mut result = Vec::new();
    for start in 0..8 {
        if mask & (1 << start) == 0 || mask & (1 << ((start + 7) % 8)) != 0 {
            continue;
        }
        let mut part = 0;
        let mut p = start;
        while mask & (1 << p) != 0 {
            part |= 1 << p;
            p = (p + 1) % 8;
        }
        result.push(part);
    }
    result.sort();
    result
}
fn axis_index(p: PointInput<'_, '_, '_>) -> usize {
    for (i, (x, y)) in [(7, 3), (2, 8), (-3, 3), (2, -2)].into_iter().enumerate() {
        let mut rx = Input::small(x, 1);
        let mut ry = Input::small(y, 1);
        let (rx, ry) = (rx.view(), ry.view());
        if overlap_support::segment::common::compare(
            p.x,
            &cosmos_numeric::QuadraticRef::rational(&rx),
            16,
        ) == core::cmp::Ordering::Equal
            && overlap_support::segment::common::compare(
                p.y,
                &cosmos_numeric::QuadraticRef::rational(&ry),
                16,
            ) == core::cmp::Ordering::Equal
        {
            return i;
        }
    }
    panic!("输出端点不是四个真实输入轴点");
}
fn masks(result: &OverlapComponents<'_, '_, '_>) -> Vec<u8> {
    let mut actual = Vec::new();
    for i in 0..result.len() {
        let mask = match result.get(i).unwrap() {
            OverlapComponent::Point(p) => 1 << (2 * axis_index(*p)),
            OverlapComponent::Arc(arc) => {
                assert!(matches!(arc.direction(), ArcDirection::Counterclockwise));
                assert_small(arc.circle().h, 2, 1);
                assert_small(arc.circle().k, 3, 1);
                assert_small(arc.circle().radius_squared, 25, 1);
                let [s, t] = arc.endpoints().map(axis_index);
                assert_ne!(s, t);
                closed_walk(s, t, false)
            }
            OverlapComponent::Segment(_) => panic!("同圆结果不能返回线段"),
        };
        actual.push(mask);
    }
    assert!(result.get(result.len()).is_none());
    actual.sort();
    actual
}
fn check_axes(indices: [usize; 4], directions: [ArcDirection; 2], expected: Vec<u8>) {
    let coords = [(7, 3), (2, 8), (-3, 3), (2, -2)];
    let specs = core::array::from_fn(|i| {
        let p = coords[indices[i / 2]];
        r(if i % 2 == 0 { p.0 } else { p.1 }, 1)
    });
    with_points(specs, |points| {
        let mut raw = [Input::small(2, 1), Input::small(3, 1), Input::small(25, 1)];
        let cv = raw.each_mut().map(Input::view);
        // 返回结果在容量/工作区已结束之后继续消费，借用只绑定真实输入。
        let result = {
            let capacity = same_carrier_overlap_capacity(5, 4).unwrap();
            let mut work = vec![0; capacity.workspace_layout().capacity()];
            circle(
                RationalCircleInput {
                    h: &cv[0],
                    k: &cv[1],
                    radius_squared: &cv[2],
                },
                points,
                directions,
                &mut work,
                &capacity,
                CancellationToken::empty(),
            )
            .unwrap()
        };
        assert_eq!(result.is_empty(), expected.is_empty());
        assert_eq!(masks(&result), expected);
    });
}

#[test]
fn all_axis_arc_pairs_match_independent_finite_closed_circle() {
    for a in 0..4 {
        for b in 0..4 {
            if a == b {
                continue;
            }
            for c in 0..4 {
                for d in 0..4 {
                    if c == d {
                        continue;
                    }
                    for cw in [false, true] {
                        let expected = components(closed_walk(a, b, false) & closed_walk(c, d, cw));
                        let (s, t, direction) = if (a + c) % 2 == 0 {
                            (a, b, CCW)
                        } else {
                            (b, a, CW)
                        };
                        check_axes(
                            [s, t, c, d],
                            [direction, if cw { CW } else { CCW }],
                            expected,
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn maximal_components_keep_seam_arc_two_arcs_arc_plus_point_and_complement_points() {
    // 各期望以真实圆周两端及CCW闭支撑给出，分量按无序匹配。
    for (indices, expected) in [
        ([3, 1, 3, 1], vec![closed_walk(3, 1, false)]),
        (
            [3, 2, 1, 0],
            vec![closed_walk(3, 0, false), closed_walk(1, 2, false)],
        ),
        ([0, 3, 2, 0], vec![1, closed_walk(2, 3, false)]),
        ([0, 2, 2, 0], vec![1, 1 << 4]),
    ] {
        let mut expected = expected;
        expected.sort();
        check_axes(indices, [CCW, CCW], expected.clone());
        check_axes(
            [indices[2], indices[3], indices[0], indices[1]],
            [CCW, CCW],
            expected,
        );
    }
}

#[test]
fn irrational_translated_circle_endpoints_are_reused_without_rounding() {
    // 圆心(2,3)，ρ=1；A=(2+√(1/2),3+√(1/2))，B=(2−√(1/2),3+√(1/2))。
    let a = [q((2, 1), true, (1, 2)), q((3, 1), true, (1, 2))];
    let b = [q((2, 1), false, (1, 2)), q((3, 1), true, (1, 2))];
    with_points(
        [a[0], a[1], r(1, 1), r(3, 1), r(3, 1), r(3, 1), b[0], b[1]],
        |p| {
            let mut raw = [Input::small(2, 1), Input::small(3, 1), Input::small(1, 1)];
            let cv = raw.each_mut().map(Input::view);
            let cap = same_carrier_overlap_capacity(2, 2).unwrap();
            let mut work = vec![0; cap.workspace_layout().capacity()];
            let result = circle(
                RationalCircleInput {
                    h: &cv[0],
                    k: &cv[1],
                    radius_squared: &cv[2],
                },
                p,
                [CCW, CCW],
                &mut work,
                &cap,
                CancellationToken::empty(),
            )
            .unwrap();
            assert_eq!(result.len(), 1);
            let OverlapComponent::Arc(arc) = result.get(0).unwrap() else {
                panic!("应为非零弧")
            };
            overlap_support::assert_point(arc.endpoints()[0], a);
            overlap_support::assert_point(arc.endpoints()[1], b);
        },
    );
}
