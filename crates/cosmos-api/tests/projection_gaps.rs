#![forbid(unsafe_code)]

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
    ArcDirection::Counterclockwise, DirectedFragment::Arc, IntegerSign, Point, ProjectionGap,
    QuadraticBranch, RawPoint32, RegionCoordinate, create_point_set_i32,
};

const X: Frame<'static> = Frame::from_integers([0, 0], [1, 0]);

fn number(v: RegionCoordinate<'_>) -> i64 {
    assert!(v.radical().is_none());
    let r = v.center();
    assert_eq!(r.denominator_limbs(), [1]);
    let sign = match r.sign() { IntegerSign::Zero => 0, IntegerSign::Positive => 1, IntegerSign::Negative => -1 };
    sign * r.numerator_limbs().iter().rev().fold(0i64, |a, &b| (a << 32) + i64::from(b))
}

fn ends(gap: ProjectionGap<'_>) -> [i64; 2] {
    [number(gap.start), number(gap.end)]
}

#[test]
fn empty_singleton_and_fully_connected_images_have_no_inner_gaps() {
    let empty = X.project_points(&create_point_set_i32(&[]).unwrap()).unwrap();
    let single = segments(&[[[1, 1], [1, 2]]], X);
    let merged = segments(&[[[2, 1], [4, 1]], [[1, 3], [2, 3]]], X);
    for p in [&empty, &single, &merged] {
        assert_eq!(p.gap_count(), 0);
        assert!(p.gap(0).is_none() && p.gap(usize::MAX).is_none());
    }
    assert!(empty.extent().is_none());
    let point = single.extent().unwrap();
    assert!(point.is_point);
    assert_eq!([number(point.start), number(point.end)], [1, 1]);
    let cover = merged.extent().unwrap();
    assert!(!cover.is_point);
    assert_eq!([number(cover.start), number(cover.end)], [1, 4]);
}

#[test]
fn a_single_point_separates_open_gaps_and_reversal_changes_their_order() {
    let original = segments(&[
        [[-8, 1], [-4, 1]], [[1, 0], [1, 1]], [[4, 3], [9, 3]],
    ], X);
    assert_eq!(original.gap_count(), 2);
    assert_eq!(ends(original.gap(0).unwrap()), [-4, 1]);
    assert_eq!(ends(original.gap(1).unwrap()), [1, 4]);
    assert!(original.gap(2).is_none() && original.gap(usize::MAX).is_none());
    let rev = original.reframe(Frame::from_integers([2, 0], [-1, 0])).unwrap();
    drop(original);
    let out = rev.extent().unwrap();
    assert_eq!([number(out.start), number(out.end)], [-7, 10]);
    assert_eq!(ends(rev.gap(0).unwrap()), [-2, 1]);
    assert_eq!(ends(rev.gap(1).unwrap()), [1, 6]);
}

#[test]
fn distinct_quadratic_singletons_keep_their_branches_and_open_middle() {
    let arc = [Arc { start: [5, 0], end: [-5, 0], center: [0, 0], direction: Counterclockwise }];
    let edge = [Segment { start: [-8, 1], end: [8, 1] }];
    let wire = |fragments: &[_]| WireSet::from_directed_contours(&[DirectedContour { fragments, closure: Open }]).unwrap();
    let image = wire(&arc).intersect_ordinary(&wire(&edge)).unwrap().project_onto_line(X).unwrap();
    assert_eq!(image.gap_count(), 1);
    let g = image.gap(0).unwrap();
    let e = image.extent().unwrap();
    assert!(!e.is_point);
    for pair in [[g.start, g.end], [e.start, e.end]] {
        for (index, v) in pair.into_iter().enumerate() {
            let (branch, root) = v.radical().unwrap();
            assert_eq!(root.numerator_limbs(), [24]);
            assert_eq!(root.denominator_limbs(), [1]);
            assert_eq!(index == 0, matches!(branch, QuadraticBranch::Negative));
        }
    }
}

#[test]
fn a_gap_smaller_than_one_nanometre_is_still_readable() {
    let f = Frame::from_integers([0, 0], [1, i64::MAX]);
    let at = |x| f.project_point(Point::try_from_i32(RawPoint32::new(x, 0)).unwrap()).unwrap();
    let image = at(0).unite(&at(1)).unwrap();
    let g = image.gap(0).unwrap();
    assert_eq!(number(g.start), 0);
    assert_eq!(g.end.center().numerator_limbs(), [1]);
    assert_eq!(g.end.center().denominator_limbs(), [2, 0, u32::MAX, 0x3fff_ffff]);
}
