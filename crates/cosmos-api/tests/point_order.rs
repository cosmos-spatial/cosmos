use core::cmp::Ordering::{Equal, Greater, Less};
use cosmos_api::{
    ArcClearanceParameter, ArcDirection::Counterclockwise, CircleTraversal, ClearanceParameter,
    ClearanceObstacle, ClearancePoint, ClearanceSupport, Point, RawPoint32, circle_obstacle_map, segment_obstacle_map,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn line(path: [Point; 2], n: u32, d: u32) -> ClearancePoint {
    let map = segment_obstacle_map(path, &[]).unwrap();
    map.locate(ClearanceParameter::from_ratio(n, d).unwrap()).unwrap().point()
}

fn circle(center: Point, start: Point, chart: u8, n: u64, d: u64) -> ClearancePoint {
    let source = CircleTraversal { center, start, direction: Counterclockwise };
    let map = circle_obstacle_map(source, &[]).unwrap();
    map.locate(ArcClearanceParameter::from_chart_ratio(chart, n, d).unwrap()).unwrap().point()
}

#[test]
fn different_paths_can_be_exactly_equidistant_without_coinciding() {
    let origin = p(0, 0);
    let a = line([p(-6, 4), p(0, 4)], 1, 2);
    let b = circle(origin, p(5, 0), 0, 1, 3);
    assert_eq!(a.compare_distance_to(b, origin).ok(), Some(Equal), "不同路径上的两个点都距原点 5 nm");
    assert_eq!(a.compare_distance_to(b, p(1, 0)).unwrap(), Greater);
    assert_eq!(b.compare_distance_to(a, p(1, 0)).unwrap(), Less);
}

#[test]
fn the_two_actual_branches_do_not_become_equal_after_squaring() {
    let origin = p(0, 0);
    let one = line([p(1, 0); 2], 1, 2);
    let zero = line([origin; 2], 0, 1);
    let cuts = segment_obstacle_map([origin, p(6, 0)], &[ClearanceObstacle {
        support: ClearanceSupport::Point(p(2, 0)), threshold_nm: 1,
    }]).unwrap();
    // 两个根在 1 和 3。平方消元以前须区分同号与异号。
    let [low, high] = [1, 2].map(|i| {
        let t = cuts.get(i).unwrap().parameter();
        assert_ne!(t.parts().branch, 0);
        cuts.locate(t).unwrap().point()
    });
    assert_eq!(one.compare_distance_to(low, origin).unwrap(), Equal);
    assert_eq!(one.compare_distance_to(high, origin).unwrap(), Less);
    assert_eq!(zero.compare_distance_to(low, origin).unwrap(), Less);
    assert_eq!(high.compare_distance_to(low, p(2, 0)).unwrap(), Equal);
}

fn ring(y: i32) -> ClearanceObstacle {
    ClearanceObstacle {
        support: ClearanceSupport::Circle { center: p(0, 0), through: p(1, y) }, threshold_nm: 1,
    }
}

fn two_cuts(y: i32) -> [ClearancePoint; 2] {
    let path = CircleTraversal { center: p(5, 0), start: p(0, 0), direction: Counterclockwise };
    let map = circle_obstacle_map(path, &[ring(y)]).unwrap();
    // 从原点向下出发，距离在前半周严格增加，依次经过半径减一和加一。
    [1, 2].map(|i| {
        let k = map.get(i).unwrap();
        assert_eq!(k.at().minimum_margin(), Some(Equal));
        let parts = k.parameter().parts();
        assert_ne!(parts.branch, 0);
        assert_ne!(parts.h, 0);
        assert_eq!(parts.r, i128::from(1 + y * y));
        map.locate(k.parameter()).unwrap().point()
    })
}

#[test]
fn independent_and_dependent_radicals_keep_their_real_values() {
    let origin = p(0, 0);
    let map = segment_obstacle_map([p(0, 1), p(4, 1)], &[ring(1)]).unwrap();
    let t = map.get(1).unwrap().parameter();
    assert_ne!(t.parts().coefficient, 0);
    let exit = map.locate(t).unwrap().point();
    let [small, a] = two_cuts(1);
    let [b, large] = two_cuts(2);
    // √2−1 < √5−1 < √2+1 < √5+1。直段切点也在 √2+1 上。
    for (x, y) in [(small, b), (b, a), (a, large), (exit, large)] {
        assert_eq!(x.compare_distance_to(y, origin).unwrap(), Less);
        assert_eq!(y.compare_distance_to(x, origin).unwrap(), Greater);
    }
    assert_eq!(exit.compare_distance_to(a, origin).unwrap(), Equal);
    assert_eq!(a.compare_distance_to(exit, p(0, 1)).unwrap(), Greater);
    assert_eq!(small.compare_distance_to(large, p(5, 0)).unwrap(), Equal);
    // 同圆下半部的纵坐标随离原点的距离严格减小，直到经过最低点。
    assert_eq!(a.compare_distance_to(large, p(5, -1)).unwrap(), Greater);
}

#[test]
fn adjacent_squared_distances_and_near_seam_points_stay_distinct() {
    let m = 1_000_000_000;
    let o = p(0, 0);
    let a = line([p(m, 0); 2], 1, 1);
    let b = line([p(m, 1); 2], 0, 1);
    assert_eq!(a.compare_distance_to(b, p(-m, 0)).unwrap(), Less);
    let t = circle(o, p(m, m), 0, u64::MAX - 1, u64::MAX);
    let end = circle(o, p(m, m), 1, 0, 1);
    assert_eq!(end.compare_distance_to(t, o).unwrap(), Equal);
    assert_eq!(t.compare_distance_to(end, p(-m, m)).unwrap(), Greater);
    let returned = circle(o, p(m, m), 3, 1, 1);
    let start = line([p(m, m); 2], 0, 1);
    assert_eq!(start.compare_distance_to(returned, p(0, -m)).unwrap(), Equal);
}

#[test]
fn small_mixed_fractions_match_integer_expansion() {
    // 直段 (−2+7s,3−2s)，圆 (2+3cosθ,1+3sinθ)，参考 (−1,2)。
    let q = p(-1, 2);
    for n in 0..=5 {
        let a = line([p(-2, 3), p(5, 1)], n, 5);
        let x = i128::from(n);
        let left = (7*x-5).pow(2) + (5-2*x).pow(2);
        for j in 0..=7 {
            let b = circle(p(2, 1), p(5, 1), 0, j, 7);
            let t = i128::from(j);
            let d = 49 + t*t;
            let right = (3*d + 3*(49-t*t)).pow(2) + (42*t-d).pow(2);
            assert_eq!(a.compare_distance_to(b, q).unwrap(), (left*d*d).cmp(&(right*25)));
        }
    }
}
