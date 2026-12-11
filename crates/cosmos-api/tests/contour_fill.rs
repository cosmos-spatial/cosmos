use cosmos_api::{
    ArcDirection, ArcDirection::Counterclockwise as Ccw, CancellationState, DirectedFragment,
    ErrorCode, ErrorStage, FillRule::{EvenOdd, NonZero}, Region, RegionGeometry,
    intersect, symmetric_difference,
};

#[path = "contour_fill/cost.rs"]
mod cost;

fn segment(start: [i32; 2], end: [i32; 2]) -> DirectedFragment {
    DirectedFragment::Segment { start, end }
}

fn closed<const N: usize>(points: [[i32; 2]; N]) -> [DirectedFragment; N] {
    core::array::from_fn(|i| segment(points[i], points[(i + 1) % N]))
}

fn arc(start: [i32; 2], end: [i32; 2], center: [i32; 2], direction: ArcDirection) -> DirectedFragment {
    DirectedFragment::Arc { start, end, center, direction }
}

#[test]
fn winding_rules_distinguish_repeats_cancellation_and_negative_faces() {
    let ring = [[0, 0], [4, 0], [4, 4], [0, 4]];
    let positive = closed(ring);
    let mut reversed = ring;
    reversed.reverse();
    let negative = closed(reversed);
    let doubled = [&positive[..], &positive[..]];
    assert_eq!(Region::from_filled_contours(&doubled, EvenOdd).unwrap().edge_count(), 0);
    assert_eq!(Region::from_filled_contours(&doubled, NonZero).unwrap().edge_count(), 4);
    assert_eq!(Region::from_directed_boundaries(&doubled).err().unwrap().code, ErrorCode::CandidateRejected);
    for rule in [EvenOdd, NonZero] {
        assert_eq!(Region::from_filled_contours(&[&positive, &negative], rule).unwrap().edge_count(), 0);
        assert_eq!(Region::from_filled_contours(&[&negative], rule).unwrap().edge_count(), 4);
    }
    assert_eq!(Region::from_directed_boundaries(&[&negative]).err().unwrap().code, ErrorCode::CandidateRejected);
}

#[test]
fn self_crossing_tangency_and_backtracking_publish_only_material_boundary() {
    let positive = closed([[0, 0], [4, 0], [4, 4], [0, 4]]);
    let tangent = closed([[4, 4], [7, 4], [7, 7], [4, 7]]);
    let bow_tie = closed([[0, 0], [4, 4], [0, 4], [4, 0]]);
    let with_bridge = closed([[0, 0], [4, 0], [4, 4], [0, 4], [0, 0], [-2, 0]]);
    for rule in [EvenOdd, NonZero] {
        let split = Region::from_filled_contours(&[&bow_tie], rule).unwrap();
        assert_eq!((split.point_count(), split.edge_count(), split.walk_count(), split.component_count()),
            (5, 6, 2, 3));
        let touching = Region::from_filled_contours(&[&positive, &tangent], rule).unwrap();
        assert_eq!((touching.point_count(), touching.edge_count(), touching.walk_count(), touching.component_count()),
            (7, 8, 2, 3));
        let folded = Region::from_filled_contours(&[&with_bridge], rule).unwrap();
        let expected = Region::rectangle([0, 0], [4, 4]).unwrap();
        assert_eq!(symmetric_difference(&folded, &expected).unwrap().edge_count(), 0);
        assert_eq!(Region::from_filled_contours(&[&with_bridge[4..]], rule).unwrap().edge_count(), 0);
    }
    for invalid in [&bow_tie[..], &with_bridge[..]] {
        assert_eq!(Region::from_directed_boundaries(&[invalid]).err().unwrap().code, ErrorCode::CandidateRejected);
    }
}

#[test]
fn major_arc_and_curve_crossings_keep_exact_analytic_geometry() {
    let major = [arc([5, 0], [0, -5], [0, 0], Ccw), segment([0, -5], [5, 0])];
    let major_strict = Region::from_directed_boundaries(&[&major]).unwrap();
    let major_fill = Region::from_filled_contours(&[&major], NonZero).unwrap();
    assert_eq!(symmetric_difference(&major_strict, &major_fill).unwrap().edge_count(), 0);
    for (region, expected) in [
        (Region::rectangle([-2, 1], [-1, 2]).unwrap(), 4),
        (Region::rectangle([3, -4], [4, -3]).unwrap(), 0),
    ] {
        assert_eq!(intersect(&major_fill, &region).unwrap().edge_count(), expected);
    }

    let circle = [arc([5, 0], [-5, 0], [0, 0], Ccw), arc([-5, 0], [5, 0], [0, 0], Ccw)];
    let band = closed([[-6, 1], [6, 1], [6, 2], [-6, 2]]);
    // 横带直接作为第二条轮廓。奇偶取消共享内部，同一次排列同时分割线和圆。
    let crossed = Region::from_filled_contours(&[&circle, &band], EvenOdd).unwrap();
    assert_eq!(crossed.walk_count(), 4);
    let mut radicands = Vec::new();
    for point in (0..crossed.point_count()).map(|id| crossed.point(id).unwrap()) {
        if let Some((_, value)) = point.0[0].radical() {
            assert!(point.0[0].center().numerator_limbs().is_empty());
            assert_eq!(value.denominator_limbs(), [1]);
            assert_eq!(value.numerator_limbs().len(), 1);
            radicands.push(value.numerator_limbs()[0]);
        }
    }
    radicands.sort_unstable();
    assert_eq!(radicands, [21, 21, 24, 24]);
    assert!((0..crossed.edge_count()).any(|id| matches!(
        crossed.edge(id).unwrap().geometry,
        RegionGeometry::Arc { radius_squared, .. }
            if radius_squared.numerator_limbs() == [25] && radius_squared.denominator_limbs() == [1]
    )));
}

#[test]
fn empty_batch_invalid_contours_and_early_cancel_have_distinct_results() {
    for result in [Region::from_directed_boundaries(&[]), Region::from_filled_contours(&[], EvenOdd)] {
        let empty = result.unwrap();
        assert_eq!((empty.point_count(), empty.edge_count(), empty.component_count()), (0, 0, 1));
    }
    let zero_length = [segment([0, 0], [0, 0])];
    let open = [segment([0, 0], [1, 1])];
    let discontinuous = [segment([0, 0], [1, 1]), segment([2, 2], [0, 0])];
    let unequal = [arc([2, 0], [0, 1], [0, 0], Ccw), segment([0, 1], [2, 0])];
    let whole_arc = [arc([1, 0], [1, 0], [0, 0], Ccw)];
    let over_point = [segment([i32::MIN, 0], [1, 1])];
    let over_center = [arc([2, 0], [0, 1], [i32::MAX, 0], Ccw)];
    let valid = closed([[0, 0], [4, 0], [4, 4], [0, 4]]);
    for (bad, code) in [
        (&[][..], ErrorCode::ContractMismatch),
        (&zero_length[..], ErrorCode::ContractMismatch),
        (&open[..], ErrorCode::ContractMismatch),
        (&discontinuous[..], ErrorCode::ContractMismatch),
        (&unequal[..], ErrorCode::ContractMismatch),
        (&whole_arc[..], ErrorCode::ContractMismatch),
        (&over_point[..], ErrorCode::CoordinateOutOfRange),
        (&over_center[..], ErrorCode::CoordinateOutOfRange),
    ] {
        for result in [
            Region::from_filled_contours(&[&valid, bad], NonZero),
            Region::from_directed_boundaries(&[&valid, bad]),
        ] {
            let error = result.err().unwrap();
            assert_eq!((error.code, error.stage), (code, Some(ErrorStage::InputValidation)));
        }
    }
    let cancellation = CancellationState::new();
    cancellation.request_cancel();
    for result in [
        Region::from_filled_contours_with_cancel(&[&discontinuous], EvenOdd, cancellation.token()),
        Region::from_directed_boundaries_with_cancel(&[&over_center], cancellation.token()),
    ] {
        assert_eq!(result.err().unwrap().code, ErrorCode::Cancelled);
    }
}
