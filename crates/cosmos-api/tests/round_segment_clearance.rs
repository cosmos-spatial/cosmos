use cosmos_api::{Point, RawPoint32, compare_round_segment_clearance as clearance};
use core::cmp::Ordering::{Equal, Greater, Less};

fn point(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

#[test]
fn round_segment_clearance_preserves_half_width_fraction_and_extremes() {
    let disk = [point(0, 7); 2];
    let segment = [point(0, 0), point(3, 8)];
    // 441/73 严格介于截断值 6 与真实的 25/4 之间。
    assert_eq!(clearance(disk, 1, segment, 2, 1), Some(Less));
    assert_eq!(clearance(segment, 2, disk, 1, 0), Some(Greater));
    assert_eq!(clearance(disk, 0, segment, 2, u32::MAX), None);
    assert_eq!(clearance(segment, 2, disk, 0, 0), None);

    let m = 1_000_000_000;
    let corner = [point(-m, -m); 2];
    let opposite = [point(m, m); 2];
    assert_eq!(clearance(corner, 1, opposite, 2, 2_828_427_123), Some(Greater));
    assert_eq!(clearance(corner, 1, opposite, 2, 2_828_427_124), Some(Less));
    assert_eq!(clearance(corner, u32::MAX, opposite, u32::MAX, 0), Some(Equal));
    let diagonal = [point(-m, -m), point(m, m)];
    assert_eq!(clearance([point(-m, m); 2], 1, diagonal, 2, 2_828_427_123), Some(Less));
    assert_eq!(clearance(corner, u32::MAX, opposite, u32::MAX, u32::MAX), Some(Less));
}

#[test]
fn round_segment_clearance_clamps_overlap_and_preserves_true_equalities() {
    let a = [point(-2, 0), point(2, 0)];
    let vertical = [point(0, -2), point(0, 2)];
    let tangent = [point(2, 3); 2];
    let parallel = [point(-1, 7), point(1, 7)];
    let collinear = [point(2, 0), point(5, 0)];
    for (b, d) in [(vertical, 1), (tangent, 3), (collinear, 3), (a, 3)] {
        assert_eq!(clearance(a, 3, b, d, 0), Some(Equal));
        assert_eq!(clearance(a, 3, b, d, 1), Some(Less));
    }
    for (threshold, ordering) in [(3, Greater), (4, Equal), (5, Less)] {
        assert_eq!(clearance(a, 3, parallel, 3, threshold), Some(ordering));
        assert_eq!(clearance([parallel[1], parallel[0]], 3, [a[1], a[0]], 3, threshold), Some(ordering));
    }
}
