#![forbid(unsafe_code)]

use cosmos_api::{
    ArcDirection::{Clockwise, Counterclockwise}, CancellationState, DirectedFragment::{self, Arc, Segment}, Disk,
    ErrorCode, ErrorStage, IntegerSign::Negative, NearestArc, Point, QuadraticBranch, RawPoint32,
    Region, RegionCoordinate, RegionPoint, RegionRational, difference, intersect, unite, union_disks,
};

fn point([x, y]: [i32; 2]) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn disk(x: i32, y: i32, diameter_nm: u32) -> Region {
    union_disks(&[Disk { center: point([x, y]), diameter_nm }]).unwrap()
}

type Ratio = (i128, u128);
type Value = (Ratio, Option<(bool, Ratio)>);

fn ratio(value: RegionRational<'_>) -> Ratio {
    let magnitude = |limbs: &[u32]| {
        assert!(limbs.len() <= 4, "固定幅值仅用于这些较小的测试预期");
        limbs.iter().rev().fold(0u128, |x, &w| (x << 32) | u128::from(w))
    };
    let n = i128::try_from(magnitude(value.numerator_limbs())).unwrap();
    (if matches!(value.sign(), Negative) { -n } else { n }, magnitude(value.denominator_limbs()))
}

fn q(num: i128, den: u128) -> Value { ((num, den), None) }
fn z(num: i128) -> Value { q(num, 1) }
fn root(center: Ratio, positive: bool, radicand: Ratio) -> Value { (center, Some((positive, radicand))) }
fn scalar(value: RegionCoordinate<'_>) -> Value {
    (ratio(value.center()), value.radical().map(|(s, r)| (matches!(s, QuadraticBranch::Positive), ratio(r))))
}
fn coordinates(point: RegionPoint<'_>) -> [Value; 2] { point.0.map(scalar) }

fn polygon<const N: usize>(vertices: [[i32; 2]; N]) -> [DirectedFragment; N] {
    core::array::from_fn(|i| Segment { start: vertices[i], end: vertices[(i + 1) % N] })
}

#[test]
fn point_distance_empty_material_boundary_and_lifecycle() {
    let empty = Region::from_directed_boundaries(&[]).unwrap();
    assert!(empty.nearest_material(point([3, 4])).unwrap().get().nearest.is_none());
    assert!(empty.nearest_material_batch(&[]).unwrap().is_empty());
    let output = {
        let square = Region::rectangle([0, 0], [10, 8]).unwrap();
        let points = [[3, 4], [0, 4], [12, 9], [3, 4]].map(point);
        square.nearest_material_batch(&points).unwrap()
    };
    assert!(output.get(4).is_none());
    for ((answer, xy), (d, closest)) in output.iter().zip([[3, 4], [0, 4], [12, 9], [3, 4]])
        .zip([(0, [3, 4]), (0, [0, 4]), (5, [10, 8]), (0, [3, 4])]) {
        assert_eq!(answer.query, xy);
        let near = answer.nearest.unwrap();
        assert_eq!(scalar(near.squared_distance), z(d));
        assert_eq!(near.points().map(coordinates).collect::<Vec<_>>(), [closest.map(z)]);
        assert_eq!(near.arc_count(), 0);
    }
    let state = CancellationState::new();
    state.request_cancel();
    let error = empty.nearest_material_with_cancel(point([0, 0]), state.token()).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::InputValidation)));
}

#[test]
fn point_distance_all_continuous_and_discrete_ties_and_quadratic_vertex() {
    let ring = |a: [i32; 2], b: [i32; 2], a2: [i32; 2], b2: [i32; 2]| [
        Arc { start: a2, end: b2, center: [0, 0], direction: Counterclockwise },
        Segment { start: b2, end: b },
        Arc { start: b, end: a, center: [0, 0], direction: Clockwise },
        Segment { start: a, end: a2 },
    ];
    let first = ring([5, 0], [0, 5], [6, 0], [0, 6]);
    let third = ring([-5, 0], [0, -5], [-6, 0], [0, -6]);
    let box_ = polygon([[-4, 4], [-3, 4], [-3, 5], [-4, 5]]);
    let result = {
        let area = Region::from_directed_boundaries(&[&first, &third, &box_]).unwrap();
        area.nearest_material(point([0, 0])).unwrap()
    };
    let nearest = result.get().nearest.unwrap();
    assert_eq!(scalar(nearest.squared_distance), z(25));
    assert_eq!(nearest.points().map(coordinates).collect::<Vec<_>>(), [[z(-3), z(4)]]);
    assert_eq!(nearest.arcs().map(|arc| match arc {
        NearestArc::Arc { start, end } => [coordinates(start), coordinates(end)],
        NearestArc::Circle => panic!("两个分离圆弧"),
    }).collect::<Vec<_>>(), [[[z(5), z(0)], [z(0), z(5)]], [[z(-5), z(0)], [z(0), z(-5)]]]);

    let lens = intersect(&disk(0, 0, 8), &disk(3, 1, 8)).unwrap();
    let got = lens.nearest_material(point([0, 5])).unwrap();
    let near = got.get().nearest.unwrap();
    assert_eq!(scalar(near.squared_distance), root((36, 1), false, (1215, 1)));
    assert_eq!(near.points().map(coordinates).collect::<Vec<_>>(),
        [[root((3, 2), false, (27, 20)), root((1, 2), true, (243, 20))]]);
}

#[test]
fn point_distance_hole_restricted_to_complete_component_with_island() {
    let shell = Region::rectangle([-12, -12], [12, 12]).unwrap();
    let material = difference(&shell, &disk(0, 0, 16)).unwrap();
    let result = material.nearest_material(point([0, 0])).unwrap();
    let near = result.get().nearest.unwrap();
    assert_eq!(scalar(near.squared_distance), z(64));
    assert!(matches!(near.arcs().next(), Some(NearestArc::Circle)));
    assert_eq!((near.point_count(), near.arc_count(), result.cost().localized_queries), (0, 1, 1));
    let island = Region::rectangle([2, -2], [6, 2]).unwrap();
    let material = unite(&material, &island).unwrap();
    let result = material.nearest_material(point([0, 0])).unwrap();
    let near = result.get().nearest.unwrap();
    assert_eq!(scalar(near.squared_distance), z(4));
    assert_eq!(near.points().map(coordinates).collect::<Vec<_>>(), [[z(2), z(0)]]);
    assert_eq!((result.cost().localized_queries, result.cost().evaluated_edges), (1, 6));
}

#[test]
fn boundary_distance_hole_and_island_use_all_real_edges() {
    let shell = Region::rectangle([-12, -12], [12, 12]).unwrap();
    let with_hole = difference(&shell, &disk(0, 0, 16)).unwrap();
    let island = Region::rectangle([1, -1], [3, 1]).unwrap();
    let material = unite(&with_hole, &island).unwrap();
    let xy = [[2, 0], [0, 0], [0, 8]];
    let got = material.nearest_boundary_batch(&xy.map(point)).unwrap();
    assert_eq!((got.cost().indexed_queries, got.cost().localized_queries), (3, 0));
    assert!(got.cost().evaluated_edges < 3 * material.edge_count());
    for (row, (d2, count)) in got.iter().zip([(1, 4), (1, 1), (0, 1)]) {
        let near = row.nearest.unwrap();
        assert_eq!(scalar(near.squared_distance), z(d2));
        assert_eq!((near.point_count(), near.arc_count()), (count, 0));
    }
    let one = material.nearest_boundary(point([0, 0])).unwrap();
    assert_eq!(one.get().nearest.unwrap().points().map(coordinates).collect::<Vec<_>>(), [[z(1), z(0)]]);
}
