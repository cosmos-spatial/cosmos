mod oracle;
mod storage;

use super::{component_keys::check_keys, oracle::{integral_point, rational}};
use crate::{
    arrangement_components_fixture::TOKEN,
    canonical_support_fixture::assert_exact,
    circle,
    event_merge_support::{arc, line, overlap::segment::q, r},
};
use cosmos_intersection::ArcDirection::{self, Clockwise as CW, Counterclockwise as CCW};
use cosmos_numeric::quadratic_comparison_capacity;
use cosmos_region_boundary::{
    RegionBoundaryComponentKeys, RegionBoundaryGeometry, RegionBoundaryNumbering,
    RegionBoundaryNumberingStorage, RegionComponentKind::{Exterior, Hole, Interior},
    build_region_boundary_numbering, region_boundary_numbering_capacity,
};
use core::cmp::Ordering::Equal;
use oracle::{assert_maps, assert_topology};

type Numbering<'a> = RegionBoundaryNumbering<'a, 'a>;

fn with_numbering(keys: &RegionBoundaryComponentKeys<'_, '_>, check: impl FnOnce(&Numbering<'_>)) {
    let plan = region_boundary_numbering_capacity(keys, TOKEN).unwrap();
    let mut output = vec![u64::MAX; plan.output_layout().capacity()];
    let numbered = {
        let mut workspace = vec![u32::MAX; plan.workspace_layout().capacity()];
        let result = build_region_boundary_numbering(keys, RegionBoundaryNumberingStorage {
            output: &mut output, workspace: &mut workspace,
        }, TOKEN).unwrap();
        workspace.fill(u32::MAX);
        result
    };
    assert!(core::ptr::eq(numbered.source_component_keys(), keys));
    check(&numbered);
}

fn assert_arc(output: &Numbering<'_>, edge: usize, carrier: [i32; 3], expected: ArcDirection) {
    let RegionBoundaryGeometry::Arc { circle, direction } = output.edge(edge).unwrap().geometry else {
        panic!("稳定边应为解析圆弧");
    };
    assert_eq!([rational(circle.h), rational(circle.k), rational(circle.radius_squared)], carrier);
    assert!(matches!((direction, expected), (CW, CW) | (CCW, CCW)));
}

fn assert_equal_edge_keys(left: &Numbering<'_>, right: &Numbering<'_>) {
    assert_eq!(left.edge_count(), right.edge_count());
    for edge in 0..left.edge_count() {
        let a = left.edge_key(edge).unwrap();
        let b = right.edge_key(edge).unwrap();
        let layout = a.comparison_workspace_layout(&b, TOKEN).unwrap();
        let mut workspace = vec![0; layout.capacity()];
        assert_eq!(a.compare(&b, &mut workspace, TOKEN).unwrap(), Equal);
    }
}

#[test]
fn tangent_hole_stable_geometry_and_references_survive_auxiliary_split() {
    let [a, b] = circle(0, 2, CCW);
    let [c, d] = circle(-1, 1, CW);
    let diagonal = line([1, -1, 0], [-3, -3], [3, 3]);
    check_keys([a, b, c, d], [0; 4], |left_keys| {
        check_keys([d, a, diagonal, c, b], [0, 0, 1, 0, 0], |right_keys| {
            with_numbering(left_keys, |left| with_numbering(right_keys, |right| {
                let pieces = |output: &Numbering<'_>| {
                    output.source_component_keys().source_walk_starts().source_partition().piece_count()
                };
                assert_eq!([pieces(left), pieces(right)], [8, 10]);
                assert_equal_edge_keys(left, right);
                let mut changed = false;
                for view in [left, right] {
                    changed |= assert_maps(view);
                    assert_eq!(view.point_count(), 3);
                    for (id, x) in [-2, 0, 2].into_iter().enumerate() {
                        assert_eq!(integral_point(view.point(id).unwrap()), [x, 0]);
                    }
                    for edge in 0..2 {
                        assert_arc(view, edge, [-1, 0, 1], CW);
                        assert_arc(view, edge + 2, [0, 0, 4], CCW);
                    }
                    assert_topology(view, &[[0, 1], [1, 0], [0, 2], [2, 0]],
                        &[(1, &[0, 1, 2, 3])],
                        &[(Exterior, &[2, 3]), (Interior, &[0]), (Hole, &[0, 1])]);
                }
                assert!(changed, "样例必须经历真实重编号");
            }));
        });
    });
}

#[test]
fn stable_order_uses_geometry_for_each_layer_and_multiple_components() {
    let [a, b] = circle(0, 5, CCW);
    let [c, d] = circle(-4, 1, CW);
    let [e, f] = circle(1, 1, CW);
    let [g, h] = circle(-9, 1, CCW);
    check_keys([
        f, a, h, d,
        line([1, 0, -9], [9, 1], [9, 2]),
        line([0, 1, -2], [9, 2], [7, 2]),
        c, b,
        line([1, 0, -7], [7, 2], [7, 1]),
        g, e,
        line([0, 1, -1], [7, 1], [9, 1]),
    ], [0; 12], |keys| with_numbering(keys, |view| {
        assert!(assert_maps(view));
        // 矩形使点的纵坐标及异型边顺序均可区分。组件按首成员键排，
        // 因而 x 位于最右的矩形早于两个圆形材料分量。
        let expected_points = [
            [-10, 0], [-8, 0], [-5, 0], [-3, 0], [0, 0], [2, 0], [5, 0],
            [7, 1], [7, 2], [9, 1], [9, 2],
        ];
        assert_eq!(view.point_count(), expected_points.len());
        for (id, expected) in expected_points.into_iter().enumerate() {
            assert_eq!(integral_point(view.point(id).unwrap()), expected);
        }
        for (edge, carrier) in [[0, 1, -2], [0, 1, -1], [1, 0, -9], [1, 0, -7]].into_iter().enumerate() {
            let RegionBoundaryGeometry::Segment(line) = view.edge(edge).unwrap().geometry else {
                panic!("线段先于圆弧");
            };
            assert_eq!([rational(line.a), rational(line.b), rational(line.c)], carrier);
        }
        for (first, carrier, direction) in [
            (4, [-9, 0, 1], CCW), (6, [-4, 0, 1], CW), (8, [0, 0, 25], CCW), (10, [1, 0, 1], CW),
        ] {
            assert_arc(view, first, carrier, direction);
            assert_arc(view, first + 1, carrier, direction);
        }
        assert_topology(view,
            &[[10, 8], [7, 9], [9, 10], [8, 7], [0, 1], [1, 0], [2, 3], [3, 2], [2, 6], [6, 2], [4, 5], [5, 4]],
            &[(1, &[0, 3, 1, 2]), (2, &[4, 5]), (3, &[6, 7, 8, 9]), (3, &[10, 11])],
            &[(Exterior, &[0, 1, 2, 3, 4, 5, 8, 9]), (Interior, &[0]), (Interior, &[1]),
                (Interior, &[2, 3]), (Hole, &[6, 7]), (Hole, &[10, 11])]);
    }));
}

#[test]
fn irrational_points_keep_their_exact_order_and_representation_equivalence() {
    let upper = arc([2, -3, 2], [3, -2], [1, -2], CCW);
    let lower = arc([2, -3, 2], [1, -2], [3, -2], CCW);
    let horizontal = line([0, 1, 3], [-1, -3], [5, -3]);
    check_keys([upper, lower], [0; 2], |anchors| {
        check_keys([lower, horizontal, upper], [0, 1, 0], |events| {
            with_numbering(anchors, |left| with_numbering(events, |right| {
                assert_equal_edge_keys(left, right);
                let expected_layout = quadratic_comparison_capacity(2).unwrap().amplitude_layout();
                for (view, in_events) in [(left, false), (right, true)] {
                    let source = view.source_component_keys();
                    let plan = region_boundary_numbering_capacity(source, TOKEN).unwrap();
                    assert_eq!(plan.workspace_layout().capacity(), expected_layout.capacity());
                    assert_eq!(view.point_count(), 2);
                    let part = source.source_walk_starts().source_partition();
                    let event_count = part.source_boundary().checked().material().faces()
                        .components().rotation().events().point_count();
                    for (id, positive) in [(0, false), (1, true)] {
                        let point = view.point(id).unwrap();
                        assert_exact(point, [q((2, 1), positive, (2, 1)), r(-3, 1)]);
                        let vertex = part.source_vertex(view.source_point(id).unwrap()).unwrap();
                        assert_eq!(vertex < event_count, in_events);
                    }
                    assert_topology(view, &[[0, 1], [1, 0]], &[(1, &[0, 1])],
                        &[(Exterior, &[0, 1]), (Interior, &[0])]);
                }
            }));
        });
    });
}
