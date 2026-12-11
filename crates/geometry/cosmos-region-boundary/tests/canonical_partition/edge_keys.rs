use super::oracle::{integral_point, rational, with_partition};
use crate::{
    arrangement_components_fixture::TOKEN,
    canonical_support_fixture::assert_exact,
    circle,
    event_merge_support::{Spec, arc, line, overlap::segment::q, r, rational_line},
    region_boundary_fixture::{extract, with_shapes},
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{ArcDirection::{Clockwise as CW, Counterclockwise as CCW}, FragmentIntersectionPoint};
use cosmos_numeric::QuadraticBranch;
use cosmos_region_boundary::{CanonicalRegionBoundary, CanonicalRegionBoundaryEdgeKey, RegionBoundaryGeometry};
use core::cmp::Ordering::{self, Equal, Less};

type Part<'a> = CanonicalRegionBoundary<'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a, 'a>;
type Key<'a> = CanonicalRegionBoundaryEdgeKey<'a, 'a, 'a, 'a, 'a>;

fn partition<const N: usize>(shape: [Spec; N], owners: [usize; N], check: impl FnOnce(&Part<'_>)) {
    with_shapes(shape, owners, 0, |checked| extract(checked, |boundary| {
        with_partition(boundary, |part| check(part));
    }));
}

fn assert_order(left: &Key<'_>, right: &Key<'_>, expected: Ordering) {
    let words = left.comparison_workspace_layout(right, TOKEN).unwrap().capacity();
    assert_eq!(words, right.comparison_workspace_layout(left, TOKEN).unwrap().capacity());
    let mut work = vec![u32::MAX; words];
    assert_eq!(left.compare(right, &mut work, TOKEN).unwrap(), expected);
    assert_eq!(right.compare(left, &mut work, TOKEN).unwrap(), expected.reverse());
}

#[test]
fn line_integer_triple_controls_order() {
    partition([
        line([2, 1, 0], [0, 0], [6, -12]),
        line([1, 0, -6], [6, -12], [6, -3]),
        line([1, 2, 0], [6, -3], [0, 0]),
    ], [0; 3], |part| {
        assert!(part.edge_key(part.edge_count()).is_none());
        let mut by_rank = [None, None, None];
        for i in 0..part.edge_count() {
            let RegionBoundaryGeometry::Segment(line) = part.edge(i).unwrap().geometry else {
                panic!("三角形只包含线段");
            };
            let rank = match [rational(line.a), rational(line.b), rational(line.c)] {
                [1, 0, -6] => 0,
                [1, 2, 0] => 1,
                [2, 1, 0] => 2,
                _ => panic!("载体不符"),
            };
            assert!(by_rank[rank].replace(part.edge_key(i).unwrap()).is_none());
        }
        let [first, second, third] = by_rank.map(Option::unwrap);
        // 若以 B/A 比较，后两条线会反序。
        assert_order(&second, &third, Less);
        assert_order(&first, &second, Less);
        assert_order(&first, &third, Less);
        assert_order(&second, &second, Equal);
    });
    partition([
        line([0, 1, -1], [1, 1], [2, 1]),
        line([1, 0, -2], [2, 1], [2, 2]),
        line([0, 1, -2], [2, 2], [1, 2]),
        line([1, 0, -1], [1, 2], [1, 1]),
    ], [0; 4], |part| {
        let minus_two = part.edge_key(at_start(part, [2, 1]).0).unwrap();
        let minus_one = part.edge_key(at_start(part, [1, 2]).0).unwrap();
        // A、B 相等时，按带符号 C 比较，而两条边的起点横坐标次序相反。
        assert_order(&minus_two, &minus_one, Less);
    });
}

#[test]
fn signed_rational_scales_and_split_order_share_line_key() {
    let start = [-1, 1];
    let mid = [2, 3];
    let end = [5, 5];
    let top = line([0, 1, -5], end, [-1, 5]);
    let left = line([1, 0, 1], [-1, 5], start);
    let wrap = |part: &Part<'_>| {
        assert_eq!(part.edge_count(), 3);
        (0..part.edge_count()).find(|&i| {
            let edge = part.edge(i).unwrap();
            edge.endpoints.map(|p| integral_point(part.point(p).unwrap())) == [start, end]
        }).unwrap()
    };
    partition([line([6, -9, 15], start, end), top, left], [0; 3], |first| {
        let first = first.edge_key(wrap(first)).unwrap();
        // 清分母得 (588,-882,1470)，gcd 为 294。
        let positive = rational_line([(1, 21), (-1, 14), (5, 42)], start, end);
        partition([top, left, positive], [0; 3], |second| {
            let second = second.edge_key(wrap(second)).unwrap();
            // 公因子 65521² 的位长为 32，除余工作值可跨字边界。
            let scale = [(-2, 65521), (3, 65521), (-5, 65521)];
            partition([top, rational_line(scale, mid, end), left, rational_line(scale, start, mid)], [0; 4], |third| {
                assert_eq!(third.piece_count(), 4);
                let edge = wrap(third);
                assert_eq!(third.edge(edge).unwrap().pieces.len(), 2);
                let third = third.edge_key(edge).unwrap();
                assert_order(&first, &second, Equal);
                assert_order(&second, &third, Equal);
                assert_order(&first, &third, Equal);
            });
        });
    });
}

#[test]
fn circle_extrema_share_keys_across_input_and_constructed_points() {
    let [top, bottom] = circle(0, 2, CCW);
    partition([top, bottom], [0; 2], |first| {
        partition([
            line([1, -1, 0], [-3, -3], [3, 3]),
            line([1, 1, 0], [-3, 3], [3, -3]),
            arc([0, 0, 4], [2, 0], [-2, 0], CCW),
            arc([0, 0, 4], [-2, 0], [2, 0], CCW),
        ], [1, 1, 0, 0], |second| {
            assert_eq!((first.edge_count(), second.edge_count()), (2, 2));
            assert_ne!(first.piece_count(), second.piece_count());
            for x in [-2, 2] {
                let (l, l_point) = at_start(first, [x, 0]);
                let (r, r_point) = at_start(second, [x, 0]);
                assert!(matches!(first.point(l_point), Some(FragmentIntersectionPoint::Constructed(_))));
                assert!(matches!(second.point(r_point), Some(FragmentIntersectionPoint::Input(_))));
                assert_order(&first.edge_key(l).unwrap(), &second.edge_key(r).unwrap(), Equal);
            }
            let left = first.edge_key(at_start(first, [-2, 0]).0).unwrap();
            let right = second.edge_key(at_start(second, [2, 0]).0).unwrap();
            assert_order(&left, &right, Less);
        });
    });
}

#[test]
fn irrational_extrema_from_subdivision_and_events_share_keys() {
    let upper = arc([2, -3, 2], [3, -2], [1, -2], CCW);
    let lower = arc([2, -3, 2], [1, -2], [3, -2], CCW);
    partition([upper, lower], [0; 2], |anchors| {
        let [left, right] = irrational_extrema(anchors, false);
        // 水平辅助线把相同的两个无理极点带入事件批，规范分割沿用其点值。
        partition([lower, line([0, 1, 3], [-1, -3], [5, -3]), upper], [0, 1, 0], |events| {
            let [event_left, event_right] = irrational_extrema(events, true);
            assert_order(&left, &event_left, Equal);
            assert_order(&right, &event_right, Equal);
            assert_order(&left, &event_right, Less);
        });
    });
}

fn irrational_extrema<'a>(part: &'a Part<'a>, comes_from_event: bool) -> [Key<'a>; 2] {
    assert_eq!(part.edge_count(), 2);
    let event_count = part.source_boundary().checked().material().faces()
        .components().rotation().events().point_count();
    let mut by_branch = [None, None];
    for i in 0..part.edge_count() {
        let v = part.edge(i).unwrap().endpoints[0];
        assert_eq!(part.source_vertex(v).unwrap() < event_count, comes_from_event);
        let point = part.point(v).unwrap();
        let FragmentIntersectionPoint::Constructed(exact) = &point else {
            panic!("极点应为无理构造点");
        };
        let (branch, _) = exact.x().components().1.unwrap();
        let positive = matches!(branch, QuadraticBranch::Positive);
        assert_exact(point, [q((2, 1), positive, (2, 1)), r(-3, 1)]);
        assert!(by_branch[usize::from(positive)].replace(part.edge_key(i).unwrap()).is_none());
    }
    by_branch.map(Option::unwrap)
}

fn at_start(part: &Part<'_>, start: [i32; 2]) -> (usize, usize) {
    (0..part.edge_count()).find_map(|i| {
        let point = part.edge(i).unwrap().endpoints[0];
        (integral_point(part.point(point).unwrap()) == start).then_some((i, point))
    }).unwrap()
}

fn arc_key<'a>(part: &'a Part<'a>) -> Key<'a> {
    let edge = (0..part.edge_count()).find(|&i| {
        matches!(part.edge(i).unwrap().geometry, RegionBoundaryGeometry::Arc { .. })
    }).unwrap();
    part.edge_key(edge).unwrap()
}

#[test]
fn endpoint_order_precedes_arc_direction_on_one_circle() {
    let circle = [0, 0, 25];
    let start = [-5, 0];
    let end = [5, 0];
    partition([arc(circle, start, end, CCW), line([0, 1, 0], end, start)], [0; 2], |lower| {
        let l = arc_key(lower);
        let segment = (0..lower.edge_count()).find(|&i| {
            matches!(lower.edge(i).unwrap().geometry, RegionBoundaryGeometry::Segment(_))
        }).unwrap();
        let segment = lower.edge_key(segment).unwrap();
        assert_eq!(segment.comparison_workspace_layout(&l, TOKEN).unwrap().capacity(), 0);
        assert_order(&segment, &l, Less);
        partition([
            arc(circle, start, end, CW),
            line([1, 0, -5], end, [5, 6]),
            line([0, 1, -6], [5, 6], [-5, 6]),
            line([1, 0, 5], [-5, 6], start),
        ], [0; 4], |upper| {
            let u = arc_key(upper);
            assert_order(&u, &l, Less);
            // 同一起点、同一终点横坐标，纵坐标先于方向且可使 CCW 排在 CW 前。
            let lower_end = [3, -4];
            let upper_end = [3, 4];
            partition([arc(circle, start, lower_end, CCW), line([1, 2, 5], lower_end, start)], [0; 2], |short_lower| {
                let short = arc_key(short_lower);
                assert_order(&short, &u, Less);
                partition([
                    arc(circle, start, upper_end, CW),
                    line([1, 0, -3], upper_end, [3, 6]),
                    line([0, 1, -6], [3, 6], [-5, 6]),
                    line([1, 0, 5], [-5, 6], start),
                ], [0; 4], |short_upper| {
                    assert_order(&short, &arc_key(short_upper), Less);
                });
            });
        });
    });
}

fn disk(h: i32, k: i32, radius: i32) -> [Spec; 2] {
    let circle = [h, k, radius * radius];
    let left = [h - radius, k];
    let right = [h + radius, k];
    [arc(circle, left, right, CCW), arc(circle, right, left, CCW)]
}

#[test]
fn circle_tuple_order_and_two_sided_workspace() {
    partition(disk(0, 0, 1), [0; 2], |a| {
        let a = a.edge_key(at_start(a, [-1, 0]).0).unwrap();
        partition(disk(0, 0, 2), [0; 2], |b| {
            let b = b.edge_key(at_start(b, [-2, 0]).0).unwrap();
            // 半径先于端点，虽然 b 的起点更小。
            assert_order(&a, &b, Less);
            assert_storage(&a, &b);
            partition(disk(0, 1, 1), [0; 2], |c| {
                let c = arc_key(c);
                assert_order(&b, &c, Less);
                partition(disk(1, 0, 1), [0; 2], |d| {
                    let d = arc_key(d);
                    assert_order(&c, &d, Less);
                });
            });
        });
    });
}

fn assert_storage(small: &Key<'_>, large: &Key<'_>) {
    let layout = |left: &Key<'_>, right: &Key<'_>| left.comparison_workspace_layout(right, TOKEN).unwrap().capacity();
    let words = layout(small, large);
    assert_eq!(words, layout(large, small));
    assert_eq!(words, layout(large, large));
    assert!(words > layout(small, small));
    let mut work = vec![u32::MAX; words + 1];
    let cancel = CancellationState::new();
    cancel.request_cancel();
    assert_eq!(small.comparison_workspace_layout(large, cancel.token()).err().unwrap().code, ErrorCode::Cancelled);
    for (left, right, expected) in [(small, large, Less), (large, small, Less.reverse())] {
        assert_eq!(left.compare(right, &mut work[..words - 1], TOKEN).unwrap_err().code,
            ErrorCode::RepresentationCapacityExceeded);
        assert_eq!(left.compare(right, &mut work, cancel.token()).unwrap_err().code, ErrorCode::Cancelled);
        assert!(work.iter().all(|&value| value == u32::MAX));
        assert_eq!(left.compare(right, &mut work, TOKEN).unwrap(), expected);
        assert_eq!(left.compare(right, &mut work, TOKEN).unwrap(), expected);
        assert_eq!(work[words], u32::MAX);
        work[..words].fill(u32::MAX);
    }
}
