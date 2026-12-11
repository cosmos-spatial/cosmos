use cosmos_api::{
    AlgebraicBoundaryPiece::{Arc, Segment}, AlgebraicCoordinate, AlgebraicPoint,
    AlgebraicPointLocation::{Boundary, Exterior, Interior}, AlgebraicRegion, ArcDirection,
    CancellationState, ErrorCode, IntegerSign, Point, RawPoint32, RegionGeometry, RegionRational,
    difference,
};
use std::{hint::black_box, time::Instant};

fn point(x: i32, y: i32) -> Point {
    Point::try_from_i32(RawPoint32::new(x, y)).unwrap()
}

fn ring(coords: &[[i32; 2]]) -> Vec<Point> { coords.iter().map(|&[x, y]| point(x, y)).collect() }

const WIDTH: i32 = 37;
const HEIGHT: i32 = 24;
const RADIUS: u32 = 6;

fn rectangle() -> [Point; 4] {
    [point(0, 0), point(WIDTH, 0), point(WIDTH, HEIGHT), point(0, HEIGHT)]
}

fn expression(value: AlgebraicCoordinate) -> [i128; 3] {
    let (constant, numerator, radicand) = value.radical_quotient().expect("本用例的精确标量应为单根式");
    [constant.into(), numerator, radicand.into()]
}

fn xy(point: AlgebraicPoint) -> [[i128; 3]; 2] { point.coordinates().map(expression) }

fn ratio(value: RegionRational<'_>) -> (i128, i128) {
    let unpack = |words: &[u32]| {
        words.iter().rev().fold(0i128, |v, &word| (v << 32) + i128::from(word))
    };
    let n = unpack(value.numerator_limbs());
    let d = unpack(value.denominator_limbs());
    (if matches!(value.sign(), IntegerSign::Negative) { -n } else { n }, d)
}

#[test]
fn slope_one_is_admitted_with_an_algebraic_carrier() {
    let region = {
        let ring = [point(0, 0), point(4, 0), point(4, 4)];
        AlgebraicRegion::offset_convex_polygon(&ring, 1).unwrap()
    };
    assert_eq!(region.boundary_piece_count(), 6);
    let Some(Segment(segment)) = region.boundary_piece(4) else {
        panic!("需读到斜边的精确载线和切点");
    };
    // −4x+4y=32/√32，等价于 y=x+√2。线端都按外法向移出。
    assert_eq!(segment.normal().map(expression), [[-4, 0, 1], [4, 0, 1]]);
    assert_eq!(expression(segment.offset()), [0, 32, 32]);
    assert_eq!(segment.endpoints().map(xy), [[[4, -4, 32], [4, 4, 32]], [[0, -4, 32], [0, 4, 32]]]);
    assert!(region.try_to_region().unwrap().is_none());
    assert_eq!(region.locate(point(2, 3)).unwrap(), Interior);
    assert_eq!(region.locate(point(2, 4)).unwrap(), Exterior);
    assert_eq!(region.locate(point(-1, 0)).unwrap(), Boundary);
    assert_eq!(region.locate(point(0, 0)).unwrap(), Interior);
    assert!(region.boundary_piece(6).is_none());
}

#[test]
fn three_four_five_survives_checked_conversion() {
    let region = AlgebraicRegion::offset_convex_polygon(&ring(&[[0, 0], [3, 4], [0, 4]]), 1).unwrap();
    let Some(Segment(segment)) = region.boundary_piece(0) else {
        panic!("首段应为 3–4–5 斜边");
    };
    assert_eq!(segment.normal().map(expression), [[4, 0, 1], [-3, 0, 1]]);
    assert_eq!(expression(segment.offset()), [0, 25, 25]);
    assert_eq!(xy(segment.endpoints()[0]), [[0, 4, 25], [0, -3, 25]]);
    let lowered = region.try_to_region().unwrap().unwrap();
    drop(region);
    assert_eq!(lowered.walk_count(), 1);
    assert!((0..lowered.point_count()).any(|i| {
        let [x, y] = lowered.point(i).unwrap().0;
        x.radical().is_none() && y.radical().is_none()
            && ratio(x.center()) == (4, 5) && ratio(y.center()) == (-3, 5)
    }));
    assert!((0..lowered.edge_count()).any(|i| {
        let RegionGeometry::Segment { a, b, c } = lowered.edge(i).unwrap().geometry else { return false; };
        let [(a, ad), (b, bd), (c, cd)] = [a, b, c].map(ratio);
        a != 0 && -3 * a * bd == 4 * b * ad && -5 * a * cd == 4 * c * ad
    }));
    assert!(difference(&lowered, &lowered).unwrap().is_empty());
}

#[test]
fn rounded_rectangle_matches_squared_distance_and_keeps_analytic_arcs() {
    // 夹取到矩形的最近点，用平方距逐一核对整纳米查询。
    let region = AlgebraicRegion::offset_convex_polygon(&rectangle(), RADIUS).unwrap();
    assert_eq!(region.boundary_piece_count(), 8);
    let centers = [[WIDTH, 0], [WIDTH, HEIGHT], [0, HEIGHT], [0, 0]];
    let mut previous_end = None;
    let mut first = None;
    for index in 0..8 {
        let ends = match region.boundary_piece(index).unwrap() {
            Segment(segment) => { assert_eq!(index % 2, 0); segment.endpoints() },
            Arc(arc) => {
                assert_eq!(index % 2, 1);
                let [x, y] = centers[index / 2];
                assert_eq!(xy(arc.center()), [[i128::from(x), 0, 1], [i128::from(y), 0, 1]]);
                assert_eq!(expression(arc.radius()), [i128::from(RADIUS), 0, 1]);
                assert!(matches!(arc.direction(), ArcDirection::Counterclockwise));
                arc.endpoints()
            },
            _ => panic!("方形边界应全为线段和圆弧"),
        };
        if index == 0 { first = Some(xy(ends[0])); }
        else { assert_eq!(previous_end, Some(xy(ends[0]))); }
        previous_end = Some(xy(ends[1]));
    }
    assert_eq!(previous_end, first);
    let radius = i32::try_from(RADIUS).unwrap();
    for y in (-radius - 1)..=(HEIGHT + radius + 1) {
        for x in (-radius - 1)..=(WIDTH + radius + 1) {
            let dx = x - x.clamp(0, WIDTH);
            let dy = y - y.clamp(0, HEIGHT);
            let expected = match (dx * dx + dy * dy).cmp(&(radius * radius)) {
                std::cmp::Ordering::Less => Interior,
                std::cmp::Ordering::Equal => Boundary,
                std::cmp::Ordering::Greater => Exterior,
            };
            assert_eq!(region.locate(point(x, y)).unwrap(), expected, "({x}, {y})");
        }
    }
    let lowered = region.try_to_region().unwrap().unwrap();
    assert_eq!(lowered.edge_count(), 8);
    assert_eq!(lowered.walk_count(), 1);
}

#[test]
fn reverse_rotate_and_collinear_subdivision_have_same_boundary() {
    let first = AlgebraicRegion::offset_convex_polygon(&rectangle(), RADIUS).unwrap();
    let other = ring(&[
        [WIDTH, HEIGHT], [WIDTH, HEIGHT / 2], [WIDTH, 0],
        [WIDTH / 2, 0], [0, 0], [0, HEIGHT],
    ]);
    let other = AlgebraicRegion::offset_convex_polygon(&other, RADIUS).unwrap();
    assert_eq!(first.boundary_piece_count(), other.boundary_piece_count());
    for i in 0..first.boundary_piece_count() {
        match (first.boundary_piece(i).unwrap(), other.boundary_piece(i).unwrap()) {
            (Segment(a), Segment(b)) => {
                assert_eq!(a.normal().map(expression), b.normal().map(expression));
                assert_eq!(expression(a.offset()), expression(b.offset()));
                assert_eq!(a.endpoints().map(xy), b.endpoints().map(xy));
            }
            (Arc(a), Arc(b)) => {
                assert!(matches!(a.direction(), ArcDirection::Counterclockwise));
                assert!(matches!(b.direction(), ArcDirection::Counterclockwise));
                assert_eq!(xy(a.center()), xy(b.center()));
                assert_eq!(expression(a.radius()), expression(b.radius()));
                assert_eq!(a.endpoints().map(xy), b.endpoints().map(xy));
            }
            _ => panic!("规范曲段类型或方向不同"),
        }
    }
}

#[test]
fn rejects_positive_turn_star_winding_and_degeneracy() {
    let star = ring(&[[0, 3], [-2, -3], [3, 1], [-3, 1], [2, -3]]);
    let twice = [rectangle(), rectangle()].concat();
    let folded = ring(&[[0, 0], [2, 0], [1, 0], [2, 2], [0, 2]]);
    let repeated = ring(&[[0, 0], [2, 0], [2, 2], [0, 2], [0, 0]]);
    let flat = ring(&[[0, 0], [1, 0], [2, 0]]);
    let concave = ring(&[[0, 0], [4, 0], [1, 1], [4, 4], [0, 4]]);
    for source in [&star[..], &twice, &folded, &repeated, &flat, &concave, &[]] {
        assert_eq!(AlgebraicRegion::offset_convex_polygon(source, 1).err().unwrap().code, ErrorCode::ContractMismatch);
    }
}

#[test]
fn zero_and_maximum_radius_keep_the_exact_domain() {
    let triangle = ring(&[[0, 0], [4, 0], [4, 4]]);
    let zero = AlgebraicRegion::offset_convex_polygon(&triangle, 0).unwrap();
    assert_eq!(zero.boundary_piece_count(), 3);
    for (p, expected) in [(point(1, 1), Boundary), (point(3, 1), Interior), (point(1, 2), Exterior)] {
        assert_eq!(zero.locate(p).unwrap(), expected);
    }
    assert_eq!(zero.try_to_region().unwrap().unwrap().edge_count(), 3);

    let extreme = ring(&[[-1_000_000_000, -1_000_000_000], [1_000_000_000, -1_000_000_000],
        [1_000_000_000, 1_000_000_000], [-1_000_000_000, 1_000_000_000]]);
    let maximum = AlgebraicRegion::offset_convex_polygon(&extreme, u32::MAX).unwrap();
    assert_eq!(maximum.locate(point(1_000_000_000, -1_000_000_000)).unwrap(), Interior);
    let lowered = maximum.try_to_region().unwrap().unwrap();
    assert!((0..lowered.point_count()).any(|i| {
        let [x, y] = lowered.point(i).unwrap().0;
        [x, y].iter().any(|axis| ratio(axis.center()) == (5_294_967_295, 1))
    }));
}

#[test]
fn cancellation_is_distinct_and_region_remains_reusable() {
    let cancel = CancellationState::new();
    cancel.request_cancel();
    assert_eq!(AlgebraicRegion::offset_convex_polygon_with_cancel(&[], 1, cancel.token()).err().unwrap().code,
        ErrorCode::Cancelled);
    let region = AlgebraicRegion::offset_convex_polygon(&rectangle(), RADIUS).unwrap();
    assert_eq!(region.try_to_region_with_cancel(cancel.token()).err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(region.locate_with_cancel(point(0, 0), cancel.token()).unwrap_err().code, ErrorCode::Cancelled);
    assert!(region.try_to_region().unwrap().is_some());
}

#[test]
#[ignore = "具名 Release 单次成本和规模检查"]
fn release_public_offset_cost() {
    for n in [1_001i32, 10_001] {
        let source: Vec<_> = (-(n / 2)..=(n / 2)).map(|x| point(x, x * x)).collect();
        let start = Instant::now();
        let region = AlgebraicRegion::offset_convex_polygon(black_box(&source), 1).unwrap();
        let elapsed = start.elapsed();
        assert_eq!(region.boundary_piece_count(), 2 * n as usize);
        assert!(region.boundary_piece(2 * n as usize - 1).is_some());
        println!("{n} 角外扩 {:.3} ms", elapsed.as_secs_f64() * 1e3);
    }
    let rect = rectangle();
    let mut offset_times = Vec::new();
    let mut conversion_times = Vec::new();
    for _ in 0..11 {
        let start = Instant::now();
        let offset = AlgebraicRegion::offset_convex_polygon(black_box(&rect), RADIUS).unwrap();
        offset_times.push(start.elapsed());
        let start = Instant::now();
        let lowered = black_box(&offset).try_to_region().unwrap().unwrap();
        conversion_times.push(start.elapsed());
        assert_eq!(lowered.edge_count(), 8);
    }
    offset_times.sort_unstable();
    conversion_times.sort_unstable();
    println!("矩形样本外扩中位 {:.3} us，转换中位 {:.3} us",
        offset_times[5].as_secs_f64() * 1e6, conversion_times[5].as_secs_f64() * 1e6);
}
