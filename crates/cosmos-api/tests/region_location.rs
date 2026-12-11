use cosmos_api::{ArcDirection, CancellationState, DirectedFragment, Disk, ErrorCode, ErrorStage, FillRule,
    Point, RawPoint32, Region, RegionPointLocation as Location, difference, union_disks, unite};
use Location::{Boundary, Exterior, Interior};

fn point([x, y]: [i32; 2]) -> Point {
    Point::try_from_i32(RawPoint32::new(x, y)).unwrap()
}

fn line(start: [i32; 2], end: [i32; 2]) -> DirectedFragment { DirectedFragment::Segment { start, end } }

fn polygon_edges(vertices: &[[i32; 2]]) -> Vec<DirectedFragment> {
    vertices.iter().zip(vertices.iter().cycle().skip(1)).map(|(&start, &end)| line(start, end)).collect()
}

fn disk(center: [i32; 2], diameter_nm: u32) -> Disk { Disk { center: point(center), diameter_nm } }

fn check(region: &Region, cases: &[([i32; 2], Location)]) {
    let queries: Vec<_> = cases.iter().map(|&(xy, _)| point(xy)).collect();
    let results = region.locate_batch(&queries).unwrap();
    assert_eq!(results.len(), cases.len());
    assert_eq!(results.get(cases.len()), None);
    for (ordinal, (actual, &(xy, expected))) in results.iter().zip(cases).enumerate() {
        assert_eq!(actual, expected, "批量查询 {ordinal}，坐标 {xy:?}");
        assert_eq!(region.locate(point(xy)).unwrap(), expected, "单点查询 {xy:?}");
    }
}

#[test]
fn hole_external_tangency_and_irrational_union_vertices() {
    let outer = union_disks(&[disk([0, 0], 20)]).unwrap();
    let inner = union_disks(&[disk([0, 0], 10)]).unwrap();
    let hole = difference(&outer, &inner).unwrap();
    check(&hole, &[([0, 0], Exterior), ([0, 5], Boundary), ([0, -5], Boundary), ([6, 0], Interior),
        ([0, 10], Boundary), ([5, 5], Interior), ([11, 0], Exterior)]);

    let tangent = union_disks(&[disk([-5, 0], 10), disk([5, 0], 10)]).unwrap();
    let common = [([0, 0], Boundary), ([0, 1], Exterior), ([0, -1], Exterior),
        ([-1, 0], Interior), ([1, 0], Interior), ([0, 0], Boundary)];
    check(&tangent, &common);
    let mixed = unite(&tangent, &Region::rectangle([20, -2], [22, 2]).unwrap()).unwrap();
    check(&mixed, &common);

    let lens = union_disks(&[disk([0, 0], 10), disk([5, 0], 10)]).unwrap();
    assert!((0..lens.point_count()).any(|i| lens.point(i).unwrap().0[1].radical().is_some()));
    let cases: Vec<_> = (-6i32..=6).rev().flat_map(|y| (-6i32..=11).rev().map(move |x| {
        // 两盘仅在无理点相交，在整点上取到任一圆内则为内，两圆都不包含才为外。
        let nearest = (x * x).min((x - 5) * (x - 5)) + y * y;
        let expected = match nearest.cmp(&25) {
            core::cmp::Ordering::Less => Interior,
            core::cmp::Ordering::Equal => Boundary,
            core::cmp::Ordering::Greater => Exterior,
        };
        ([x, y], expected)
    })).collect();
    check(&lens, &cases);
}

#[test]
fn long_arc_continues_across_both_vertical_extrema() {
    let outline = [DirectedFragment::Arc { start: [5, 0], end: [3, -4], center: [0, 0], direction: ArcDirection::Counterclockwise },
        line([3, -4], [5, 0])];
    let region = Region::from_filled_contours(&[&outline], FillRule::EvenOdd).unwrap();
    let cases: Vec<_> = (-6i32..=6).flat_map(|y| (-6i32..=6).rev().map(move |x| {
        // 半径五的闭盘与有向弦的材料半平面相交。
        let radial = x * x + y * y;
        let side = 20 + 2 * y - 4 * x;
        let expected = if radial > 25 || side < 0 { Exterior }
            else if radial == 25 || side == 0 { Boundary } else { Interior };
        ([x, y], expected)
    })).collect();
    check(&region, &cases);
}

#[test]
fn many_tall_edges_across_query_heights_and_result_lifetime() {
    let rings: Vec<_> = (0..32i32).map(|i| {
        let x = 4 * i;
        polygon_edges(&[[x, -100], [x + 2, -100], [x + 2, 100], [x, 100]])
    }).collect();
    let borrowed: Vec<_> = rings.iter().map(Vec::as_slice).collect();
    let region = Region::from_filled_contours(&borrowed, FillRule::EvenOdd).unwrap();
    let cases: Vec<_> = (0..128i32).flat_map(|i| [0, 1, 2, 3, 1].into_iter().map(move |offset| {
        let x = ((51 * i) % 32) * 4 + offset;
        let y = 63 - ((67 * i) % 128);
        let expected = match offset { 0 | 2 => Boundary, 1 => Interior, _ => Exterior };
        ([x, y], expected)
    })).collect();
    let queries: Vec<_> = cases.iter().map(|&(xy, _)| point(xy)).collect();
    let results = region.locate_batch(&queries).unwrap();
    assert!(results.cost().peak_controlled_bytes > results.cost().borrowed_bytes + results.cost().result_allocation_bytes);
    drop(region);
    drop(queries);
    assert_eq!(results.len(), cases.len());
    assert!(results.iter().eq(cases.iter().map(|&(_, expected)| expected)));
}

#[test]
fn empty_and_cancelled_inputs_and_wide_disk() {
    let empty = union_disks(&[]).unwrap();
    assert!(empty.locate_batch(&[]).unwrap().is_empty());
    check(&empty, &[([0, 0], Exterior), ([0, 0], Exterior)]);
    let state = CancellationState::new();
    state.request_cancel();
    let one = empty.locate_with_cancel(point([0, 0]), state.token()).unwrap_err();
    let batch = empty.locate_batch_with_cancel(&[], state.token()).err().unwrap();
    for error in [one, batch] {
        assert_eq!((error.code, error.stage, error.input_index),
            (ErrorCode::Cancelled, Some(ErrorStage::InputValidation), None));
    }

    let disk = union_disks(&[disk([-1_000_000_000, -1_000_000_000], u32::MAX)]).unwrap();
    check(&disk, &[([1_000_000_000, 1_000_000_000], Exterior), ([0, 0], Interior),
        ([1_000_000_000, -1_000_000_000], Interior), ([-1_000_000_000, -1_000_000_000], Interior)]);
}
