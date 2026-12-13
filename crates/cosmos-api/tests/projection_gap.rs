#![forbid(unsafe_code)]

use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_api::{
    ContourClosure::Open, DirectedContour, DirectedFragment::Segment, LineProjection,
    LineProjectionFrame as Frame, WireSet,
};

fn segments(ranges: &[[[i32; 2]; 2]], frame: Frame<'_>) -> LineProjection {
    let edges = ranges.iter().map(|&[start, end]| Segment { start, end }).collect::<Vec<_>>();
    let contours = edges.iter().map(|edge| DirectedContour {
        closure: Open, fragments: core::slice::from_ref(edge),
    }).collect::<Vec<_>>();
    WireSet::from_directed_contours(&contours).unwrap().project_onto_line(frame).unwrap()
}

use cosmos_api::{
    ArcDirection::Counterclockwise, CancellationState, CancellationToken, DirectedFragment::Arc,
    ErrorCode, ErrorStage, Point, RawPoint32, create_point_set_i32,
};

const X: Frame<'static> = Frame::from_integers([0, 0], [1, 0]);

fn crossing(cx: i32, y: i32, axis: Frame<'_>) -> LineProjection {
    let arc = [Arc { start: [cx + 5, 0], end: [cx, 5], center: [cx, 0], direction: Counterclockwise }];
    let edge = [Segment { start: [cx, y], end: [cx + 7, y] }];
    let wire = |fragments: &[_]| WireSet::from_directed_contours(&[DirectedContour { fragments, closure: Open }]).unwrap();
    let hit = wire(&arc).intersect_ordinary(&wire(&edge)).unwrap();
    let image = hit.project_onto_line(axis).unwrap();
    let row = image.interval(0).unwrap();
    assert_eq!(image.interval_count(), 1);
    assert!(row.is_point && row.start.radical().is_some());
    image
}

#[test]
fn correlated_roots_cancel_and_three_radicals_are_compared_without_rounding() {
    // 两个相同支的交点横坐标相差 7，平移不改变根项。
    let left = crossing(0, 1, X);
    let right = crossing(7, 1, X);
    assert_eq!(left.compare_gap_nm(&right, 7).unwrap(), Some(Equal));
    // 帧方向非单位，投影真距 (15+2√21−2√24)/√5 在 (6,7) 内。
    let f = Frame::from_integers([5, -3], [2, 1]);
    let a = crossing(0, 1, f);
    let b = crossing(7, 2, f);
    let to = Frame::from_integers([11, 0], [-6, -3]);
    for (a, b) in [(a.reframe(to).unwrap(), b.reframe(to).unwrap()), (b, a)] {
        assert_eq!(a.compare_gap_nm(&b, 6).unwrap(), Some(Greater));
        assert_eq!(a.compare_gap_nm(&b, 7).unwrap(), Some(Less));
        assert_eq!(a.compare_gap_nm(&b, u64::MAX).unwrap(), Some(Less));
    }
}

#[test]
fn a_strictly_positive_subnanometre_gap_is_distinct_from_zero() {
    let f = Frame::from_integers([0, 0], [1, i64::MAX]);
    let project = |x| f.project_point(Point::try_from_i32(RawPoint32::new(x, 0)).unwrap()).unwrap();
    let (a, b) = (project(0), project(1));
    assert_eq!(a.compare_gap_nm(&b, 0).unwrap(), Some(Greater));
    assert_eq!(b.compare_gap_nm(&a, 1).unwrap(), Some(Less));
}

#[test]
fn an_early_equality_cannot_mask_a_closer_component_or_a_closed_touch() {
    let a = segments(&[[[0, 1], [3, 1]], [[14, 2], [21, 2]]], X);
    let b = segments(&[[[8, 1], [9, 1]], [[23, 6], [23, 7]]], X);
    assert_eq!(a.compare_gap_nm(&b, 5).unwrap(), Some(Less));
    assert_eq!(a.compare_gap_nm(&b, 2).unwrap(), Some(Equal));
    for x in [14, 15, 21] {
        let c = segments(&[[[x, 3], [x, 4]]], X);
        let d = b.unite(&c).unwrap();
        assert_eq!(d.compare_gap_nm(&a, 0).unwrap(), Some(Equal));
        assert_eq!(a.compare_gap_nm(&d, 1).unwrap(), Some(Less));
    }
}

#[test]
fn same_owner_empty_and_bad_frame_cancellation_are_distinct() {
    let empty = create_point_set_i32(&[]).unwrap();
    let a = X.project_points(&empty).unwrap();
    let b = Frame::from_integers([0, 0], [-1, 0]).project_points(&empty).unwrap();
    let x = segments(&[[[2, 9], [4, 9]]], X);
    assert_eq!(a.compare_gap_nm(&a, 0).unwrap(), None);
    assert_eq!(x.compare_gap_nm(&a, 5).unwrap(), None);
    assert_eq!(a.compare_gap_nm(&x, 0).unwrap(), None);
    let (same, cost) = x.compare_gap_nm_with_cost(&x, 0, CancellationToken::empty()).unwrap();
    assert_eq!(same, Some(Equal));
    assert_eq!((cost.result_allocation_bytes, cost.projected_edge_count), (0, 0));
    let err = a.compare_gap_nm(&b, 0).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::ContractMismatch, Some(ErrorStage::InputValidation)));
    let state = CancellationState::new();
    state.request_cancel();
    let err = a.compare_gap_nm_with_cancel(&b, 1, state.token()).err().unwrap();
    assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}

#[test]
fn merged_oblique_intervals_match_all_raw_pairs_including_parallel_and_perpendicular_lines() {
    let raw = [
        [[-7, 1], [0, 1]], [[-1, 4], [0, 2]], [[8, 3], [10, 2]], [[30, 1], [36, 4]],
        [[9, 0], [13, 2]], [[19, 1], [24, 7]], [[25, 3], [24, 5]], [[36, 4], [37, 5]],
    ];
    for [u, v] in [[2i32, 1], [-3, 4], [5, -2]] {
        let frame = Frame::from_integers([3, 7], [i64::from(u), i64::from(v)]);
        let dots = raw.map(|s| {
            let mut r = s.map(|[x, y]| x * u + y * v);
            r.sort();
            r
        });
        for k in 1..=4 {
            let a = segments(&raw[..k], frame);
            let b = segments(&raw[k+1..], frame);
            let mut min = i32::MAX;
            for &[lo, hi] in &dots[..k] {
                for &[p, q] in &dots[k+1..] {
                    min = min.min((lo - q).max(p - hi).max(0));
                }
            }
            for d in [0, 1, 2, 4, 7, 12, 33] {
                let target = (min * min).cmp(&(d * d * (u * u + v * v)));
                assert_eq!(a.compare_gap_nm(&b, d as u64).unwrap(), Some(target));
                assert_eq!(b.compare_gap_nm(&a, d as u64).unwrap(), Some(target));
            }
        }
    }
}

#[test]
fn reversed_non_unit_distance_includes_the_threshold_equality() {
    let f = Frame::from_integers([2, 1], [-3, 0]);
    let a = segments(&[[[-9, 0], [1, 0]]], f);
    let b = segments(&[[[8, 4], [10, 5]]], f);
    for (limit, order) in [(7, Equal), (6, Greater), (8, Less)] {
        let actual: Option<Ordering> = a.compare_gap_nm(&b, limit).expect("间距为 7 纳米");
        assert_eq!(actual, Some(order));
        assert_eq!(b.compare_gap_nm(&a, limit).unwrap(), actual);
    }
}
