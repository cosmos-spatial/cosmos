use super::{expect_walks, integral, polygon, rect, release, TOKEN};
use crate::{difference_published_segments, intersect_published_segments, union_published_segments};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole, Interior};

#[test]
fn union_removes_shared_edge_but_preserves_point_contact() {
    let a = release(rect(0, 0, 2, 2));
    let adjacent = release(rect(2, 0, 4, 2));
    let union = union_published_segments(&a, &adjacent, TOKEN).unwrap();
    expect_walks(&union, &[&[[0, 0], [4, 0], [4, 2], [0, 2]].map(integral)]);
    assert_eq!(union.component_count(), 2);

    let touching = release(rect(2, 2, 4, 4));
    let union = union_published_segments(&a, &touching, TOKEN).unwrap();
    expect_walks(&union, &[
        &[[0, 0], [2, 0], [2, 2], [0, 2]].map(integral),
        &[[2, 2], [4, 2], [4, 4], [2, 4]].map(integral),
    ]);
    let kinds: Vec<_> = (0..union.component_count())
        .map(|index| union.component(index).unwrap().kind).collect();
    assert_eq!(kinds, [Exterior, Interior, Interior]);
    assert_ne!(union.walk(0).unwrap().left_component, union.walk(1).unwrap().left_component);
}

#[test]
fn difference_creates_clockwise_hole_and_preserves_operand_order() {
    let a = release(rect(0, 0, 10, 10));
    let b = release(rect(3, 2, 7, 8));
    let difference = difference_published_segments(&a, &b, TOKEN).unwrap();
    expect_walks(&difference, &[
        &[[0, 0], [10, 0], [10, 10], [0, 10]].map(integral),
        &[[3, 2], [3, 8], [7, 8], [7, 2]].map(integral),
    ]);
    let kinds: Vec<_> = (0..difference.component_count())
        .map(|index| difference.component(index).unwrap().kind).collect();
    assert_eq!(kinds, [Exterior, Interior, Hole]);
    let hole = difference.component(2).unwrap();
    assert_eq!(hole.member_count(), 4);
    for edge in hole.members() {
        assert_eq!(difference.edge(edge).unwrap().right_component, 2);
    }

    let reversed = difference_published_segments(&b, &a, TOKEN).unwrap();
    expect_walks(&reversed, &[]);
    assert_eq!(reversed.component_count(), 1);
    assert_eq!(reversed.component(0).unwrap().kind, Exterior);
}

#[test]
fn shared_edges_disjoint_and_empty_operands_keep_exact_set_semantics() {
    let a = release(rect(0, 0, 3, 3));
    let b = release(rect(1, 0, 4, 3));
    let expected_a = [[0, 0], [3, 0], [3, 3], [0, 3]].map(integral);
    let expected_union = [[0, 0], [4, 0], [4, 3], [0, 3]].map(integral);
    for (left, right) in [(&a, &b), (&b, &a)] {
        let merged = union_published_segments(left, right, TOKEN).unwrap();
        expect_walks(&merged, &[&expected_union]);
    }
    for (left, right, expected) in [
        (&a, &b, [[0, 0], [1, 0], [1, 3], [0, 3]]),
        (&b, &a, [[3, 0], [4, 0], [4, 3], [3, 3]]),
        (&a, &release(rect(3, 0, 4, 3)), [[0, 0], [3, 0], [3, 3], [0, 3]]),
        (&a, &release(rect(6, 0, 7, 3)), [[0, 0], [3, 0], [3, 3], [0, 3]]),
    ] {
        let remaining = difference_published_segments(left, right, TOKEN).unwrap();
        expect_walks(&remaining, &[&expected.map(integral)]);
    }

    let empty = release([]);
    for (left, right) in [(&a, &a), (&a, &empty), (&empty, &a)] {
        let merged = union_published_segments(left, right, TOKEN).unwrap();
        expect_walks(&merged, &[&expected_a]);
    }
    let remaining = difference_published_segments(&a, &empty, TOKEN).unwrap();
    expect_walks(&remaining, &[&expected_a]);
    for (left, right) in [(&a, &a), (&empty, &a), (&empty, &empty)] {
        let remaining = difference_published_segments(left, right, TOKEN).unwrap();
        expect_walks(&remaining, &[]);
        assert_eq!(remaining.component_count(), 1);
    }
    expect_walks(&union_published_segments(&empty, &empty, TOKEN).unwrap(), &[]);
}

#[test]
fn exact_non_integer_vertices_survive_difference_union_and_intersection() {
    let difference = {
        let triangle = release(polygon([[0, 0], [3, 0], [0, 2]]));
        let clip = release(rect(-1, -1, 1, 3));
        difference_published_segments(&triangle, &clip, TOKEN).unwrap()
    };
    let rational = [(1, 1), (4, 3)];
    expect_walks(&difference, &[&[integral([1, 0]), integral([3, 0]), rational]]);
    let union = {
        let patch = release(rect(1, -1, 3, 0));
        union_published_segments(&difference, &patch, TOKEN).unwrap()
    };
    drop(difference);
    expect_walks(&union, &[&[integral([1, -1]), integral([3, -1]), integral([3, 0]), rational]]);

    let intersection = {
        let clip = release(rect(-1, 1, 4, 3));
        intersect_published_segments(&union, &clip, TOKEN).unwrap()
    };
    drop(union);
    expect_walks(&intersection, &[&[integral([1, 1]), [(3, 2), (1, 1)], rational]]);
}
