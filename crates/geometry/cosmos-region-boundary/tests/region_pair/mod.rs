use crate::{
    TOKEN, circle,
    event_merge_support::{Spec, each_open, fragments, line},
    region_boundary_fixture::{with_checked, with_checked_material, with_face_embedding},
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::ArcDirection::{Clockwise as CW, Counterclockwise as CCW};
use cosmos_region_boundary::{
    RegionIntersectionDimension::{self, Area, Curve, Empty, Point},
    region_intersection_dimension,
};

fn rectangle([[x0, x1], [y0, y1]]: [[i32; 2]; 2]) -> [Spec; 4] {
    [
        line([0, 1, -y0], [x0, y0], [x1, y0]),
        line([1, 0, -x1], [x1, y0], [x1, y1]),
        line([0, 1, -y1], [x1, y1], [x0, y1]),
        line([1, 0, -x0], [x0, y1], [x0, y0]),
    ]
}

/// 直接对闭区间求交，一维非零区间的个数就是积集的维度。
fn rectangle_oracle(a: [[i32; 2]; 2], b: [[i32; 2]; 2]) -> RegionIntersectionDimension {
    let widths = core::array::from_fn::<_, 2, _>(|i| {
        a[i][1].min(b[i][1]) - a[i][0].max(b[i][0])
    });
    match widths {
        [x, y] if x < 0 || y < 0 => Empty,
        [0, 0] => Point,
        [0, _] | [_, 0] => Curve,
        _ => Area,
    }
}

fn assert_pair<const N: usize>(
    shapes: [Spec; N],
    owners: [usize; N],
    count: usize,
    expected: RegionIntersectionDimension,
) {
    fragments(shapes, |input| {
        with_face_embedding(&each_open(&input), |faces, embedding| {
            with_checked_material(faces, embedding, &owners, count, 0, |a| {
                with_checked_material(faces, embedding, &owners, count, 1, |b| {
                    assert_eq!(region_intersection_dimension(a, b, TOKEN).unwrap(), expected);
                    assert_eq!(region_intersection_dimension(b, a, TOKEN).unwrap(), expected);
                });
            });
        });
    });
}

#[test]
fn rectangles_match_closed_interval_dimension() {
    let a = [[0, 4], [0, 4]];
    for b in [
        [[4, 6], [4, 6]],
        [[4, 6], [1, 3]],
        [[2, 6], [2, 6]],
        [[1, 3], [1, 3]],
        [[5, 6], [4, 6]],
    ] {
        let [a0, a1, a2, a3] = rectangle(a);
        let [b0, b1, b2, b3] = rectangle(b);
        assert_pair(
            [a0, a1, a2, a3, b0, b1, b2, b3],
            [0, 0, 0, 0, 1, 1, 1, 1],
            2,
            rectangle_oracle(a, b),
        );
    }
}

#[test]
fn tangent_disks_and_a_filled_circular_hole_keep_their_exact_dimensions() {
    let [a, b] = circle(-1, 1, CCW);
    let [c, d] = circle(1, 1, CCW);
    assert_pair([a, b, c, d], [0, 0, 1, 1], 2, Point);

    let [outer_a, outer_b] = circle(0, 2, CCW);
    let [hole_a, hole_b] = circle(0, 1, CW);
    let [disk_a, disk_b] = circle(0, 1, CCW);
    assert_pair(
        [outer_a, outer_b, hole_a, hole_b, disk_a, disk_b],
        [0, 0, 0, 0, 1, 1],
        2,
        Curve,
    );
}

#[test]
fn contact_at_different_vertices_of_an_auxiliary_edge_is_disjoint() {
    let [a, b, c, d] = rectangle([[0, 2], [0, 2]]);
    let [e, f, g, h] = rectangle([[4, 6], [0, 2]]);
    let bridge = line([0, 1, -1], [2, 1], [4, 1]);
    assert_pair([a, b, c, d, e, f, g, h, bridge], [0, 0, 0, 0, 1, 1, 1, 1, 2], 3, Empty);
}

#[test]
fn disjoint_components_contribute_the_maximum_dimension() {
    let [a, b, c, d] = rectangle([[0, 2], [0, 2]]);
    let [e, f, g, h] = rectangle([[2, 4], [2, 4]]);
    let [i, j, k, l] = rectangle([[6, 8], [0, 2]]);
    for (right, expected) in [([[8, 10], [0, 2]], Curve), ([[7, 10], [0, 2]], Area)] {
        let [m, n, o, p] = rectangle(right);
        assert_pair(
            [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p],
            [0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1],
            2,
            expected,
        );
    }
}

#[test]
fn region_pair_validates_binding_empty_self_and_cancelled_queries() {
    fragments(rectangle([[0, 2], [0, 2]]), |input| {
        let contours = each_open(&input);
        with_face_embedding(&contours, |faces, embedding| {
            let owners = [0; 4];
            let copied_owners = owners;
            with_checked_material(faces, embedding, &owners, 2, 0, |a| {
                assert_eq!(region_intersection_dimension(a, a, TOKEN), Ok(Area));
                with_checked_material(faces, embedding, &copied_owners, 2, 0, |copy| {
                    assert!(!core::ptr::eq(
                        a.material().contour_owners(),
                        copy.material().contour_owners(),
                    ));
                    assert_eq!(region_intersection_dimension(a, copy, TOKEN), Ok(Area));
                });
                with_checked_material(faces, embedding, &owners, 2, 1, |empty| {
                    assert_eq!(region_intersection_dimension(a, empty, TOKEN), Ok(Empty));
                    assert_eq!(region_intersection_dimension(empty, a, TOKEN), Ok(Empty));
                    assert_eq!(region_intersection_dimension(empty, empty, TOKEN), Ok(Empty));
                });
                with_checked_material(faces, embedding, &[1; 4], 2, 0, |other| {
                    assert_eq!(
                        region_intersection_dimension(a, other, TOKEN).unwrap_err().code,
                        ErrorCode::ContractMismatch,
                    );
                });
                with_checked_material(faces, embedding, &owners, 3, 0, |other| {
                    assert_eq!(
                        region_intersection_dimension(a, other, TOKEN).unwrap_err().code,
                        ErrorCode::ContractMismatch,
                    );
                });
                with_checked(&contours, &owners, 0, |other| {
                    assert_eq!(
                        region_intersection_dimension(a, other, TOKEN).unwrap_err().code,
                        ErrorCode::ContractMismatch,
                    );
                    let cancel = CancellationState::new();
                    cancel.request_cancel();
                    for b in [a, other] {
                        assert_eq!(
                            region_intersection_dimension(a, b, cancel.token()).unwrap_err().code,
                            ErrorCode::Cancelled,
                        );
                    }
                });
                assert_eq!(region_intersection_dimension(a, a, TOKEN), Ok(Area));
            });
        });
    });
    with_checked(&[], &[], 0, |empty| {
        assert_eq!(region_intersection_dimension(empty, empty, TOKEN), Ok(Empty));
    });
}
