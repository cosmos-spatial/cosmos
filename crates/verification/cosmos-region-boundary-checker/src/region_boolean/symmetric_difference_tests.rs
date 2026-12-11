use super::{TOKEN, check_budget_and_cancellation, expect_walks, integral, point, rect, release};
use crate::{
    MaterialBooleanOperation::SymmetricDifference, PublishedRegion, boolean_published_regions,
};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole, Interior};

fn symmetric_difference(a: &PublishedRegion, b: &PublishedRegion) -> PublishedRegion {
    boolean_published_regions(a, b, SymmetricDifference, TOKEN).unwrap()
}

#[test]
fn equal_and_empty_symmetric_difference_have_exact_results() {
    let a = release(rect(0, 0, 3, 2));
    let equal = release(rect(0, 0, 3, 2));
    let empty = release([]);
    for (left, right) in [(&a, &a), (&a, &equal), (&empty, &empty)] {
        let result = symmetric_difference(left, right);
        expect_walks(&result, &[]);
        assert_eq!(result.component_count(), 1);
        assert_eq!(result.component(0).unwrap().kind, Exterior);
    }
    for (left, right) in [(&a, &empty), (&empty, &a)] {
        let result = symmetric_difference(left, right);
        expect_walks(&result, &[&[[0, 0], [3, 0], [3, 2], [0, 2]].map(integral)]);
        assert_eq!(result.component_count(), 2);
    }
}

#[test]
fn symmetric_difference_erases_a_common_seam_and_keeps_point_contact() {
    let a = release(rect(0, 0, 2, 2));
    let adjacent = release(rect(2, 0, 4, 2));
    let touching = release(rect(2, 2, 4, 4));

    let result = symmetric_difference(&a, &adjacent);
    expect_walks(&result, &[&[[0, 0], [4, 0], [4, 2], [0, 2]].map(integral)]);
    assert_eq!(result.component_count(), 2);

    let result = symmetric_difference(&a, &touching);
    expect_walks(&result, &[
        &[[0, 0], [2, 0], [2, 2], [0, 2]].map(integral),
        &[[2, 2], [4, 2], [4, 4], [2, 4]].map(integral),
    ]);
    assert_eq!(result.component_count(), 3);
    assert_ne!(result.walk(0).unwrap().left_component, result.walk(1).unwrap().left_component);
}

#[test]
fn alternating_symmetric_difference_sectors_keep_walks_and_hole_incidence() {
    let a = release(rect(0, 0, 4, 3));
    let b = release(rect(2, 1, 6, 4));
    let a_only = [[0, 0], [4, 0], [4, 1], [2, 1], [2, 3], [0, 3]].map(integral);
    let b_only = [[2, 3], [4, 3], [4, 1], [6, 1], [6, 4], [2, 4]].map(integral);
    // 两个交叉点处外部与孔仅点接触，孔的四条边分属两条材料游走。
    let hole = [[2, 1], [2, 3], [4, 3], [4, 1]].map(integral);

    for (left, right) in [(&a, &b), (&b, &a)] {
        let result = symmetric_difference(left, right);
        expect_walks(&result, &[&a_only, &b_only]);
        assert_eq!(result.component_count(), 4);
        assert_ne!(result.walk(0).unwrap().left_component, result.walk(1).unwrap().left_component);
        let mut returned_hole_edges = Vec::new();
        for walk_id in 0..2 {
            let walk = result.walk(walk_id).unwrap();
            let mut vertices: Vec<_> = walk.edges()
                .map(|id| point(&result, result.edge(id).unwrap().endpoints[0]))
                .collect();
            let start = vertices.iter().enumerate().min_by_key(|(_, v)| *v).unwrap().0;
            vertices.rotate_left(start);
            assert!(vertices == a_only || vertices == b_only);
            let mut hole_side_count = 0;
            for id in walk.edges() {
                let edge = result.edge(id).unwrap();
                let component = result.component(edge.right_component).unwrap();
                if component.kind == Hole {
                    assert!(component.members().any(|member| member == id));
                    returned_hole_edges.push(edge.endpoints.map(|p| point(&result, p)));
                    hole_side_count += 1;
                }
            }
            assert_eq!(hole_side_count, 2);
        }
        let mut expected_hole_edges =
            core::array::from_fn::<_, 4, _>(|i| [hole[i], hole[(i + 1) % hole.len()]]);
        expected_hole_edges.sort_unstable();
        returned_hole_edges.sort_unstable();
        assert_eq!(returned_hole_edges, expected_hole_edges);
        let recovered = symmetric_difference(&result, right);
        let expected = if core::ptr::eq(left, &a) {
            [[0, 0], [4, 0], [4, 3], [0, 3]]
        } else {
            [[2, 1], [6, 1], [6, 4], [2, 4]]
        };
        expect_walks(&recovered, &[&expected.map(integral)]);
    }
}

#[test]
fn symmetric_difference_creates_a_clockwise_hole_and_cleans_up_on_failure() {
    let a = release(rect(0, 0, 6, 5));
    let b = release(rect(1, 2, 4, 4));
    let result = check_budget_and_cancellation([&a, &b], SymmetricDifference, super::super::LineArc);
    expect_walks(&result, &[
        &[[0, 0], [6, 0], [6, 5], [0, 5]].map(integral),
        &[[1, 2], [1, 4], [4, 4], [4, 2]].map(integral),
    ]);
    let kinds: Vec<_> = (0..result.component_count())
        .map(|id| result.component(id).unwrap().kind).collect();
    assert_eq!(kinds, [Exterior, Interior, Hole]);
    let hole = result.component(2).unwrap();
    assert_eq!(hole.member_count(), 4);
    for id in hole.members() {
        let edge = result.edge(id).unwrap();
        assert_eq!((edge.left_component, edge.right_component), (1, 2));
    }
}
