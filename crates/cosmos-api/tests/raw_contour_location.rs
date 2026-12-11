use cosmos_api::{CancellationState, DirectedFragment, ErrorCode, ErrorStage, FillRule::{self, EvenOdd, NonZero},
    Point, RawPoint32, Region, RegionPointLocation as Location};
use Location::{Boundary, Exterior, Interior};

fn point([x, y]: [i32; 2]) -> Point {
    Point::try_from_i32(RawPoint32::new(x, y)).unwrap()
}

fn paired(rings: &[&[[i32; 2]]], rule: FillRule, queries: &[[i32; 2]]) -> Vec<Location> {
    let source: Vec<Vec<_>> = rings.iter().map(|ring| ring.iter().copied().map(point).collect()).collect();
    let borrowed: Vec<_> = source.iter().map(Vec::as_slice).collect();
    let points: Vec<_> = queries.iter().copied().map(point).collect();
    let actual = Region::locate_filled_contours_batch(&borrowed, rule, &points).unwrap();
    assert_eq!(actual.len(), points.len());
    assert!(actual.cost().peak_controlled_bytes > actual.cost().borrowed_bytes);
    assert!(actual.cost().result_allocation_bytes >= points.len() as u64);
    assert_eq!(actual.cost().borrowed_bytes,
        (core::mem::size_of_val(borrowed.as_slice()) + core::mem::size_of_val(points.as_slice())
            + rings.iter().map(|ring| core::mem::size_of_val(*ring)).sum::<usize>()) as u64);

    let fragments: Vec<Vec<_>> = rings.iter().map(|ring| ring.iter().copied()
        .zip(ring.iter().copied().cycle().skip(1))
        .map(|(start, end)| DirectedFragment::Segment { start, end }).collect()).collect();
    let borrowed: Vec<_> = fragments.iter().map(Vec::as_slice).collect();
    let old = Region::from_filled_contours(&borrowed, rule).unwrap();
    drop(source);
    drop(points);
    for (&xy, location) in queries.iter().zip(actual.iter()) {
        assert_eq!(location, old.locate(point(xy)).unwrap(), "查询 {xy:?}，规则 {rule:?}");
    }
    actual.iter().collect()
}

#[test]
fn winding_selection_at_covered_edges_and_cut_ins() {
    let square = [[0, 0], [8, 0], [8, 8], [0, 8]];
    let reverse = [[0, 8], [8, 8], [8, 0], [0, 0]];
    let adjacent = [[8, 0], [16, 0], [16, 8], [8, 8]];
    let nested = [[2, 2], [6, 2], [6, 6], [2, 6]];
    let cut_in = [[0, 0], [8, 0], [8, 8], [0, 8], [0, 0], [-4, 0]];
    let bridge_hole = [[0, 0], [8, 0], [8, 8], [0, 8], [0, 0],
        [2, 2], [2, 6], [6, 6], [6, 2], [2, 2]];
    let points = [[4, 0], [8, 4], [2, 4], [4, 4], [0, 0], [-2, 0], [1, 1], [4, 0]];
    assert_eq!(paired(&[&square, &square], EvenOdd, &points), [Exterior; 8]);
    assert_eq!(paired(&[&square, &reverse], NonZero, &points), [Exterior; 8]);
    for rule in [EvenOdd, NonZero] {
        assert_eq!(paired(&[&square, &adjacent], rule, &points)[1], Interior);
        assert_eq!(paired(&[&cut_in], rule, &points)[5], Exterior);
        assert_eq!(paired(&[&bridge_hole], rule, &points),
            [Boundary, Boundary, Boundary, Exterior, Boundary, Exterior, Interior, Boundary]);
    }
    assert_eq!(paired(&[&square, &nested], NonZero, &points)[2], Interior);
    assert_eq!(paired(&[&square, &nested], EvenOdd, &points)[2], Boundary);
}

#[test]
fn crossing_tangency_and_wide_coordinates() {
    let bow_tie = [[-6, -6], [6, 6], [-6, 6], [6, -6]];
    let tangent = [[6, 6], [12, 6], [12, 12], [6, 12]];
    let opposed = [[0, -8], [0, 8]];
    let points: Vec<_> = (-9..=13).flat_map(|y| (-8..=13).rev().map(move |x| [x, y])).collect();
    for rule in [EvenOdd, NonZero] {
        paired(&[&bow_tie, &tangent, &opposed], rule, &points);
        let limit = 1_000_000_000;
        let wide = [[-limit, -limit], [limit, limit], [-limit, limit], [limit, -limit]];
        let probes = [[-limit, limit], [0, 0], [limit - 1, limit - 2], [0, -1], [0, 1], [0, 0]];
        assert_eq!(paired(&[&wide], rule, &probes), [Boundary, Boundary, Exterior, Interior, Interior, Boundary]);
    }
}

#[test]
fn empty_invalid_and_cancelled_raw_inputs() {
    let q = point([0, 0]);
    let pair = [q, point([1, 2])];
    for source in [&[][..], &[q], &[q, q], &[q, pair[1], q]] {
        let error = Region::locate_filled_contours_batch(&[source], NonZero, &[]).err().unwrap();
        assert_eq!((error.code, error.stage), (ErrorCode::ContractMismatch, Some(ErrorStage::InputValidation)));
    }
    let empty = Region::locate_filled_contours_batch(&[&pair], NonZero, &[]).unwrap();
    assert!(empty.is_empty());
    let result = Region::locate_filled_contours_batch(&[], EvenOdd, &[q, q]).unwrap();
    assert!(result.iter().eq([Exterior; 2]));
    let state = CancellationState::new();
    state.request_cancel();
    let error = Region::locate_filled_contours_batch_with_cancel(&[&[]], EvenOdd, &[], state.token()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}

#[test]
fn borrowed_storage_unites_aliases_without_removing_winding_occurrences() {
    let ring = [[0, 0], [4, 0], [4, 4], [0, 4]].map(point);
    let copy = ring;
    let curves = [&ring[..], &ring[..]];
    let separate = [&ring[..], &copy[..]];
    let directory = core::mem::size_of_val(&curves) as u64;
    let point_storage = core::mem::size_of_val(&ring) as u64;
    let alias = Region::locate_filled_contours_batch(&curves, EvenOdd, &ring).unwrap();
    let distinct = Region::locate_filled_contours_batch(&separate, EvenOdd, &ring).unwrap();
    assert_eq!(alias.cost().borrowed_bytes, directory + point_storage);
    assert_eq!(distinct.cost().borrowed_bytes, directory + 2 * point_storage);
    assert!(alias.iter().eq([Exterior; 4]));
    assert!(distinct.iter().eq(alias.iter()));
    assert!(Region::locate_filled_contours_batch(&curves, NonZero, &ring).unwrap().iter().eq([Boundary; 4]));
    let state = CancellationState::new();
    let cancellable = Region::locate_filled_contours_batch_with_cancel(&curves, EvenOdd, &ring, state.token()).unwrap();
    assert_eq!(cancellable.cost().borrowed_bytes,
        alias.cost().borrowed_bytes + core::mem::size_of::<CancellationState>() as u64);
    assert!(cancellable.iter().eq(alias.iter()));

    let points = [[0, 0], [4, 0], [4, 4], [0, 4], [-4, 4], [-4, 0], [8, -4], [12, -9]].map(point);
    let partial = [&points[2..6], &points[..4], &points[4..]];
    let separated = partial.map(|vertices| vertices.to_vec());
    let separated = separated.each_ref().map(Vec::as_slice);
    let actual = Region::locate_filled_contours_batch(&partial, NonZero, &points[1..7]).unwrap();
    let expected = Region::locate_filled_contours_batch(&separated, NonZero, &points[1..7]).unwrap();
    assert_eq!(actual.cost().borrowed_bytes,
        (core::mem::size_of_val(&partial) + core::mem::size_of_val(&points)) as u64);
    assert_eq!(actual.len(), 6);
    assert!(actual.iter().eq(expected.iter()));
}
