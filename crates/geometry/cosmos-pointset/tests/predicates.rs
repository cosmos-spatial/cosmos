use core::cmp::Ordering::{Equal, Greater, Less};

use cosmos_pointset::{
    Orientation, Point, PointSet, RawPoint32, RawPoint64, compare_point_segment_squared_distance,
    compare_segment_segment_squared_distance, compare_squared_distance, compare_xy,
    create_point_set_i32, create_point_set_i64, on_closed_segment, orientation,
};

const M: i32 = 1_000_000_000;

fn point(x: i32, y: i32) -> Point {
    Point::try_from_i32(RawPoint32::new(x, y)).unwrap()
}

fn cross(a: (i32, i32), b: (i32, i32)) -> i128 {
    i128::from(a.0) * i128::from(b.1) - i128::from(a.1) * i128::from(b.0)
}

fn distance(a: (i32, i32), b: (i32, i32)) -> i128 {
    let ax = i128::from(a.0);
    let ay = i128::from(a.1);
    let bx = i128::from(b.0);
    let by = i128::from(b.1);
    ax * ax + ay * ay + bx * bx + by * by - 2 * (ax * bx + ay * by)
}

#[test]
fn predicates_match_independent_exact_reference_on_extremes_and_degeneracies() {
    let coords = [
        (-M, -M), (-M, 0), (-M, M), (-1, -1), (0, 0), (0, 1), (0, M),
        (1, 1), (M - 1, M - 2), (M, -M), (M, 0), (M, 1), (M, M - 1), (M, M),
    ];
    let points = coords.map(|(x, y)| point(x, y));
    for (i, &a) in coords.iter().enumerate() {
        for (j, &b) in coords.iter().enumerate() {
            assert_eq!(compare_xy(points[i], points[j]), a.cmp(&b));
            for (k, &c) in coords.iter().enumerate() {
                // 三角形带符号面积用鞋带公式独立求值。
                let area = cross(a, b) + cross(b, c) + cross(c, a);
                let expected = match area.cmp(&0) {
                    Less => Orientation::Clockwise,
                    Equal => Orientation::Collinear,
                    Greater => Orientation::Counterclockwise,
                };
                assert_eq!(orientation(points[i], points[j], points[k]), expected);
                // 对共线点，直径判据涵盖线段两端及退化的单点线段。
                let in_diameter = distance(a, c) + distance(b, c) <= distance(a, b);
                assert_eq!(on_closed_segment(points[k], points[i], points[j]), area == 0 && in_diameter);
                for (l, &d) in coords.iter().enumerate() {
                    assert_eq!(compare_squared_distance(points[i], points[j], points[k], points[l]),
                        distance(a, b).cmp(&distance(c, d)));
                }
            }
        }
    }
    assert_eq!(orientation(point(0, 0), point(M, M - 1), point(M - 1, M - 2)), Orientation::Clockwise);
    assert_eq!(compare_squared_distance(point(-M, 0), point(M, 0), point(-M, 0), point(M, 1)), Less);
}

#[test]
fn canonical_set_equality_and_read_back_values_use_public_entries() {
    fn check_eq<T: Eq>(_: &T) {}
    let a = create_point_set_i32(&[RawPoint32::new(M, M), RawPoint32::new(-M, -M), RawPoint32::new(M, M)]).unwrap();
    let b = create_point_set_i64(&[RawPoint64::new(-i64::from(M), -i64::from(M)), RawPoint64::new(i64::from(M), i64::from(M))]).unwrap();
    let same_length = create_point_set_i32(&[RawPoint32::new(-M, -M), RawPoint32::new(M, M - 1)]).unwrap();
    let prefix = create_point_set_i32(&[RawPoint32::new(-M, -M)]).unwrap();
    check_eq(&a);
    assert!(a == b);
    assert!(a == a.try_clone().unwrap());
    assert!(a != same_length);
    assert!(a != prefix);
    let empty = create_point_set_i64(&[]).unwrap();
    assert!(PointSet::default() == empty && empty != a);

    let lo = a.get(0i32).unwrap();
    let hi = a.iter().last().unwrap();
    drop(a);
    assert_eq!(compare_xy(lo, hi), Less);
    assert!(on_closed_segment(Point::default(), lo, hi));
    assert_eq!(orientation(lo, hi, Point::default()), Orientation::Collinear);
    assert_eq!(compare_squared_distance(lo, hi, point(-M, M), point(M, -M)), Equal);
}

#[test]
fn point_segment_threshold_preserves_fractional_projection_and_range_extremes() {
    let origin = point(0, 0);
    let query = point(1, 0);
    let corner = point(1, 1);
    for diagonal in [[origin, corner], [corner, origin]] {
        assert_eq!(compare_point_segment_squared_distance(query, diagonal, 0), Greater);
        assert_eq!(compare_point_segment_squared_distance(query, diagonal, 1), Less);
    }
    let edge = [point(-M, -M), point(M, M)];
    let query = point(M, -M);
    let threshold = 2_000_000_000_000_000_000;
    for (value, expected) in [(threshold - 1, Greater), (threshold, Equal), (threshold + 1, Less), (u64::MAX, Less)] {
        assert_eq!(compare_point_segment_squared_distance(query, edge, value), expected);
    }
    let horizontal = [origin, point(2, 0)];
    for query in [point(-3, 4), point(5, 4)] {
        assert_eq!(compare_point_segment_squared_distance(query, horizontal, 25), Equal);
    }
    assert_eq!(compare_point_segment_squared_distance(point(3, 4), [origin; 2], 25), Equal);
}

#[test]
fn segment_threshold_handles_crossing_contact_and_disjoint_closest_pairs() {
    let seg = |(ax, ay), (bx, by)| [point(ax, ay), point(bx, by)];
    let horizontal = seg((-2, 0), (2, 0));
    for (first, second, exact) in [
        (horizontal, seg((0, -2), (0, 2)), 0),
        (horizontal, seg((1, 0), (3, 0)), 0),
        (horizontal, seg((2, 0), (3, 1)), 0),
        (horizontal, seg((0, 0), (0, 0)), 0),
        (horizontal, seg((3, 0), (5, 0)), 1),
        (horizontal, seg((-1, 3), (1, 3)), 9),
        (seg((0, 0), (0, 0)), seg((3, 4), (3, 4)), 25),
    ] {
        for ([a, b], [c, d]) in [(first, second), (second, first)] {
            assert_eq!(compare_segment_segment_squared_distance([a, b], [c, d], exact), Equal);
            assert_eq!(compare_segment_segment_squared_distance([b, a], [d, c], exact + 1), Less);
            if exact > 0 {
                assert_eq!(compare_segment_segment_squared_distance([a, b], [c, d], exact - 1), Greater);
            }
        }
    }
}
