mod component_keys;
mod edge_keys;
mod numbering;
mod oracle;
mod storage;
mod walk_starts;

use crate::{
    annulus, circle,
    canonical_support_fixture::assert_exact,
    event_merge_support::{arc, line, overlap::segment::q, p, r},
    region_boundary_fixture::{extract, with_shapes},
};
use cosmos_intersection::ArcDirection::{Clockwise as CW, Counterclockwise as CCW};
use cosmos_region_boundary::{RegionBoundaryGeometry, RegionComponentKind::{Exterior, Hole}};
use oracle::{assert_arc, rational, with_partition};

#[test]
fn auxiliary_diagonal_preserves_exact_annulus_partition() {
    let check = |checked: &cosmos_support_checker::CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
                 pieces| {
        extract(checked, |boundary| with_partition(boundary, |part| {
            assert_eq!((part.point_count(), part.edge_count(), part.walk_count()), (4, 4, 2));
            assert_eq!(part.piece_count(), pieces);
            let mut rings = Vec::new();
            let mut crosses_original_start = false;
            for w in 0..2 {
                let walk = part.walk(w).unwrap();
                let edges: Vec<_> = walk.edges.map(|e| part.edge(e).unwrap()).collect();
                assert_eq!(edges.len(), 2);
                assert_eq!(edges[0].endpoints, [edges[1].endpoints[1], edges[1].endpoints[0]]);
                let kind = boundary.component_kind(edges[0].right_component).unwrap();
                let (radius, dir) = match kind {
                    Exterior => (2, CCW),
                    Hole => (1, CW),
                    _ => panic!("边界右侧必须是外部或孔"),
                };
                rings.push(radius);
                for edge in edges {
                    assert_eq!(boundary.component_kind(edge.right_component), Some(kind));
                    assert_arc(&edge, [0, 0, radius * radius], dir);
                    let first = oracle::integral_point(part.point(edge.endpoints[0]).unwrap());
                    assert_eq!(first[0].abs(), radius);
                    assert_eq!(first[1], 0);
                    assert_exact(part.point(edge.endpoints[1]).unwrap(), p([-first[0], 0]));
                    crosses_original_start |= edge.pieces.clone().map(|i| part.source_edge(i).unwrap())
                        .collect::<Vec<_>>().windows(2).any(|pair| pair[1] < pair[0]);
                }
            }
            rings.sort_unstable();
            assert_eq!(rings, [1, 2]);
            assert!(crosses_original_start, "规范块应跨越原游走起点");
        }));
    };
    with_shapes(annulus(), [0; 4], 0, |checked| check(checked, 8));
    let [a, b, c, d] = annulus();
    with_shapes(
        [a, b, c, d, line([1, -1, 0], [-3, -3], [3, 3])],
        [0, 0, 0, 0, 1],
        0,
        |checked| check(checked, 12),
    );
}

#[test]
fn partial_long_arc_removes_extreme_and_collinear_chord_partition() {
    with_shapes(
        [
            arc([0, 0, 25], [3, 4], [3, -4], CCW),
            line([2, 0, -6], [3, -4], [3, 0]),
            line([-1, 0, 3], [3, 0], [3, 4]),
        ],
        [0; 3],
        0,
        |checked| extract(checked, |boundary| with_partition(boundary, |part| {
            assert_eq!((part.point_count(), part.edge_count(), part.walk_count()), (2, 2, 1));
            for i in 0..2 {
                let edge = part.edge(i).unwrap();
                let (start, end) = match edge.geometry {
                    RegionBoundaryGeometry::Arc { .. } => {
                        assert_arc(&edge, [0, 0, 25], CCW);
                        ([3, 4], [3, -4])
                    }
                    RegionBoundaryGeometry::Segment(line) => {
                        let scale = rational(line.a);
                        assert_ne!(scale, 0);
                        assert_eq!([rational(line.b), rational(line.c)], [0, -3 * scale]);
                        ([3, -4], [3, 4])
                    }
                };
                assert_eq!(edge.pieces.len(), 2);
                assert_exact(part.point(edge.endpoints[0]).unwrap(), p(start));
                assert_exact(part.point(edge.endpoints[1]).unwrap(), p(end));
            }
        })),
    );
}

#[test]
fn complete_circles_across_crescent_walks_preserve_all_four_extrema() {
    let top = [0, 4];
    let bottom = [0, -4];
    with_shapes(
        [
            arc([-3, 0, 25], top, bottom, CCW),
            arc([3, 0, 25], bottom, top, CW),
            arc([3, 0, 25], bottom, top, CCW),
            arc([-3, 0, 25], top, bottom, CW),
        ],
        [0; 4],
        0,
        |checked| extract(checked, |boundary| with_partition(boundary, |part| {
            assert_eq!((part.point_count(), part.edge_count(), part.walk_count()), (6, 8, 2));
            let mut seen = Vec::new();
            for w in 0..2 {
                let walk = part.walk(w).unwrap();
                assert_eq!(walk.edges.len(), 4);
                for i in walk.edges {
                    let edge = part.edge(i).unwrap();
                    let RegionBoundaryGeometry::Arc { circle, direction } = edge.geometry else {
                        panic!("月牙边界应由圆弧组成");
                    };
                    let from = oracle::integral_point(part.point(edge.endpoints[0]).unwrap());
                    let to = oracle::integral_point(part.point(edge.endpoints[1]).unwrap());
                    let center = rational(circle.h);
                    assert_eq!([rational(circle.k), rational(circle.radius_squared)], [0, 25]);
                    let anchor = match (center, direction) {
                        (-3, CCW) => [-8, 0],
                        (-3, CW) => [2, 0],
                        (3, CCW) => [8, 0],
                        (3, CW) => [-2, 0],
                        _ => panic!("月牙圆心不符"),
                    };
                    let [start, end] = if center < 0 { [top, bottom] } else { [bottom, top] };
                    assert!((from == start && to == anchor) || (from == anchor && to == end));
                    assert!(!seen.contains(&(center, from, to)));
                    seen.push((center, from, to));
                }
            }
            assert_eq!(seen.len(), 8);
            assert_eq!(boundary.interior_components().len(), 2);
        })),
    );
}

#[test]
fn tangent_disks_keep_shared_point_outside_axis_anchors() {
    with_shapes(
        [
            arc([0, 1, 1], [1, 1], [-1, 1], CCW),
            arc([0, 1, 1], [-1, 1], [1, 1], CCW),
            arc([0, -1, 1], [1, -1], [-1, -1], CCW),
            arc([0, -1, 1], [-1, -1], [1, -1], CCW),
        ],
        [0; 4],
        0,
        |checked| extract(checked, |boundary| with_partition(boundary, |part| {
            assert_eq!((part.point_count(), part.edge_count(), part.walk_count()), (5, 6, 2));
            let mut touches = Vec::new();
            for w in 0..2 {
                let walk = part.walk(w).unwrap();
                assert_eq!(walk.edges.len(), 3);
                let entries: Vec<_> = walk.edges.map(|i| part.edge(i).unwrap().endpoints[0]).collect();
                touches.push(entries.into_iter().filter(|&i| {
                    oracle::integral_point(part.point(i).unwrap()) == [0, 0]
                }).collect::<Vec<_>>());
            }
            assert_eq!(touches[0].len(), 1);
            assert_eq!(touches[0], touches[1]);
        })),
    );
}

#[test]
fn tangent_hole_keeps_both_right_components_in_one_walk() {
    let [a, b] = circle(0, 2, CCW);
    let [c, d] = circle(-1, 1, CW);
    with_shapes([a, b, c, d], [0; 4], 0, |checked| {
        extract(checked, |boundary| with_partition(boundary, |part| {
            assert_eq!((part.point_count(), part.edge_count(), part.walk_count()), (3, 4, 1));
            let mut outside = 0;
            for i in part.walk(0).unwrap().edges {
                let edge = part.edge(i).unwrap();
                match boundary.component_kind(edge.right_component).unwrap() {
                    Exterior => {
                        outside += 1;
                        assert_arc(&edge, [0, 0, 4], CCW);
                    }
                    Hole => assert_arc(&edge, [-1, 0, 1], CW),
                    _ => panic!("区域右侧必须是外部或孔"),
                }
            }
            assert_eq!(outside, 2);
        }));
    });
}

#[test]
fn full_circle_reuses_constructed_irrational_extrema() {
    with_shapes(
        [
            arc([2, -3, 2], [3, -2], [1, -2], CCW),
            arc([2, -3, 2], [1, -2], [3, -2], CCW),
        ],
        [0; 2],
        0,
        |checked| extract(checked, |boundary| with_partition(boundary, |part| {
            assert_eq!((part.point_count(), part.edge_count()), (2, 2));
            let mut signs = [false; 2];
            for i in 0..2 {
                use cosmos_intersection::FragmentIntersectionPoint::Constructed;
                use cosmos_numeric::QuadraticBranch::Positive;

                let edge = part.edge(i).unwrap();
                assert_arc(&edge, [2, -3, 2], CCW);
                let from = part.point(edge.endpoints[0]).unwrap();
                let Constructed(point) = &from else { panic!("极值需借构造点") };
                let (branch, _) = point.x().components().1.unwrap();
                let positive = matches!(branch, Positive);
                assert_exact(from, [q((2, 1), positive, (2, 1)), r(-3, 1)]);
                assert_exact(part.point(edge.endpoints[1]).unwrap(), [q((2, 1), !positive, (2, 1)), r(-3, 1)]);
                signs[usize::from(positive)] = true;
            }
            assert_eq!(signs, [true; 2]);
        })),
    );
}
