use core::cmp::Ordering::Equal;
use cosmos_api::{
    AlgebraicDistanceGeometry as Geo, AlgebraicMetricScalar, AlgebraicNearestPoints, OrdinaryIntersection,
    PointSet, RawPoint32, Region, create_point_set_i32, intersect_ordinary, nearest_algebraic_points, unite,
};

use cosmos_api::{
    AlgebraicRegion, ArcDirection::Counterclockwise, CancellationState, ContourClosure::Open, DirectedContour,
    DirectedFragment as Edge, DistanceGeometry, ErrorCode, Point, WireSet, bridge, difference,
    nearest_algebraic_points_with_cancel,
};

fn set<const N: usize>(values: [[i32; 2]; N]) -> PointSet {
    create_point_set_i32(&values.map(|[x, y]| RawPoint32::new(x, y))).unwrap()
}

fn measure(a: Geo<'_>, b: Geo<'_>, n: u64) -> AlgebraicNearestPoints {
    let pair = nearest_algebraic_points(a, b).unwrap().expect("非空集合之间须交付一组达值点对");
    assert_eq!(pair.distance_nm().compare_integer_nm(n).unwrap(), Equal);
    pair
}

fn exact(point: [AlgebraicMetricScalar<'_>; 2], expected: [i64; 2]) {
    for (v, n) in point.into_iter().zip(expected) {
        assert_eq!(v.compare_integer(n).unwrap(), Equal);
    }
}

fn mixed() -> OrdinaryIntersection {
    let rect = |a, b| Region::rectangle(a, b).unwrap();
    let a = rect([0, 0], [30, 4]);
    let b = unite(&rect([0, 2], [5, 6]), &rect([10, 4], [16, 8])).unwrap();
    let b = unite(&b, &rect([30, 4], [32, 6])).unwrap();
    intersect_ordinary(&a, &b).unwrap()
}

#[test]
fn a_later_point_inside_material_has_zero_distance() {
    let pair = {
        let common = mixed();
        let points = set([[-9, -9], [2, 3], [40, 2], [2, 3]]);
        assert_eq!(points.len(), 3);
        measure((&points).into(), (&common).into(), 0)
    };
    exact(pair.left(), [2, 3]);
    exact(pair.right(), [2, 3]);
}

fn xy(x: i32, y: i32) -> Geo<'static> {
    DistanceGeometry::Point(Point::try_from_i32(RawPoint32::new(x, y)).unwrap()).into()
}

fn circle(r: i32) -> [Edge; 2] {
    let ends = [[-r, 0], [r, 0]];
    [0, 1].map(|i| Edge::Arc {
        start: ends[i], end: ends[1 - i], center: [0, 0], direction: Counterclockwise,
    })
}

fn disk(r: i32) -> Region { Region::from_directed_boundaries(&[&circle(r)]).unwrap() }
fn line(y: i32) -> Edge { Edge::Segment { start: [-9, y], end: [9, y] } }
fn net(edges: &[Edge]) -> WireSet {
    let rows: Vec<_> = edges.iter().map(|e| DirectedContour {
        fragments: core::slice::from_ref(e), closure: Open,
    }).collect();
    WireSet::from_directed_contours(&rows).unwrap()
}

#[test]
fn point_curve_and_area_are_selected_from_the_same_combination() {
    let r = mixed();
    let all = Geo::from(&r);
    exact(measure(all, xy(3, 8), 4).left(), [3, 4]);
    exact(measure(xy(12, 9), all, 5).right(), [12, 4]);
    exact(measure(all, xy(33, 8), 5).left(), [30, 4]);
    let target = set([[8, 4], [29, 4], [40, 4]]);
    measure((&target).into(), r.area().into(), 3);
    measure((&target).into(), r.contact_curves().into(), 2);
    measure(r.isolated_points().into(), (&target).into(), 1);
    let shape = AlgebraicRegion::offset_region(&Region::rectangle([12, 8], [14, 10]).unwrap(), 0).unwrap();
    let b = AlgebraicRegion::intersect_ordinary((&shape, &shape)).unwrap();
    measure(all, (&b).into(), 4);
    measure(b.area().into(), r.contact_curves().into(), 4);
}

#[test]
fn common_arcs_are_closed_supports_and_holes_stay_open() {
    let fill = disk(5);
    let ring = difference(&disk(9), &fill).unwrap();
    let seam = intersect_ordinary(&fill, &ring).unwrap();
    let whole = intersect_ordinary(&ring, &ring).unwrap();
    let sites = set([[0, 0], [0, 2]]);
    measure((&whole).into(), (&sites).into(), 3);
    measure((&seam).into(), xy(0, 0), 5);
    exact(measure(seam.contact_curves().into(), xy(6, 8), 5).left(), [3, 4]);
    measure((&seam).into(), (&whole).into(), 0);
}

#[test]
fn quadratic_wire_points_and_retained_chords_remain_exact() {
    use core::cmp::Ordering::{Greater, Less};
    let circle = net(&circle(5));
    let cuts = net(&[line(2)]).intersect_ordinary(&circle).unwrap();
    assert_eq!(cuts.isolated_points().point_count(), 2);
    let clip = net(&[line(0), line(5)]).intersect_region_ordinary(&disk(5)).unwrap();
    measure((&clip).into(), xy(0, 6), 1);
    measure(clip.curves().into(), xy(0, 6), 6);
    measure(clip.isolated_points().into(), clip.curves().into(), 5);
    measure((&cuts).into(), (&clip).into(), 2);
    measure(cuts.isolated_points().into(), (&circle).into(), 0);
    let pair = nearest_algebraic_points((&cuts).into(), xy(9, 2)).unwrap().unwrap();
    drop(cuts);
    let [x, y] = pair.left();
    assert_eq!(x.compare_integer(4).unwrap(), Greater);
    assert_eq!(x.compare_integer(5).unwrap(), Less);
    assert_eq!(y.compare_integer(2).unwrap(), Equal);
    assert_eq!(pair.distance_nm().compare_integer_nm(4).unwrap(), Greater);
    assert_eq!(pair.distance_nm().compare_integer_nm(5).unwrap(), Less);
}

#[test]
fn point_sets_match_small_integer_minima_and_count_each_allocation_once() {
    let a = set([[-40, -4], [-16, 12], [-3, 9], [5, 6], [50, 0]]);
    let b = set([[-19, 16], [-5, -3], [11, 2], [12, 17], [37, 1]]);
    let mut best = i64::MAX;
    for p in a.iter() {
        for q in b.iter() {
            let dx = i64::from(p.x()) - i64::from(q.x());
            let dy = i64::from(p.y()) - i64::from(q.y());
            best = best.min(dx * dx + dy * dy);
        }
    }
    assert_eq!(best, 25);
    let pair = measure((&a).into(), (&b).into(), 5);
    exact(pair.left(), [-16, 12]);
    exact(pair.right(), [-19, 16]);
    // 到 [-9,9]×{0} 的垂足若越界，取较近闭端。
    let segment = net(&[line(0)]);
    let squared = a.iter().map(|p| {
        let x = p.x();
        i64::from(x - x.clamp(-9, 9)).pow(2) + i64::from(p.y()).pow(2)
    }).min().unwrap();
    assert_eq!(squared, 36);
    exact(measure((&segment).into(), (&a).into(), 6).left(), [5, 0]);

    let shared = a.try_clone().unwrap();
    let other = set([[50, 0], [5, 6], [-3, 9], [-16, 12], [-40, -4]]);
    let covered = |u: &PointSet, v: &PointSet| bridge::distance_covered(u.into(), v.into()).unwrap();
    let charge = a.borrowed_bytes().unwrap();
    assert_eq!(covered(&a, &a), charge);
    assert_eq!(covered(&a, &shared), charge + core::mem::size_of::<PointSet>() as u64);
    assert_eq!(covered(&a, &other), charge + other.borrowed_bytes().unwrap());
    measure((&a).into(), (&shared).into(), 0);
}

#[test]
fn empty_parts_and_precancelled_calls_do_not_issue_a_witness() {
    let a = Region::rectangle([0, 0], [3, 3]).unwrap();
    let b = Region::rectangle([4, 4], [5, 5]).unwrap();
    let no_region = intersect_ordinary(&a, &b).unwrap();
    let no_wire = net(&[line(9)]).intersect_region_ordinary(&a).unwrap();
    let empty = PointSet::default();
    let state = CancellationState::new();
    state.request_cancel();
    for source in [Geo::from(&empty), (&no_region).into(), (&no_wire).into(),
        no_region.contact_curves().into(), no_region.isolated_points().into(), no_wire.isolated_points().into()] {
        assert!(nearest_algebraic_points(source, xy(0, 0)).unwrap().is_none());
        let error = nearest_algebraic_points_with_cancel(xy(0, 0), source, state.token()).err().unwrap();
        assert_eq!(error.code, ErrorCode::Cancelled);
    }
}
