use core::cmp::Ordering::Equal;
use cosmos_api::{
    ClearanceCondition::StrictlyGreater, ClearanceObstacle, ClearanceSupport, Point, RawPoint32,
    RouteDomain::Travel, RoutePiece, route_clearance_profile,
};

fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn obstacle(q: Point, threshold_nm: u32) -> ClearanceObstacle {
    ClearanceObstacle { support: ClearanceSupport::Point(q), threshold_nm }
}

#[test]
fn an_excluded_limit_beats_every_available_farther_point() {
    let q = p(0, 0);
    let pieces = [
        RoutePiece::Line([q, p(5, 0)]),
        RoutePiece::Line([p(5, 0), p(5, 3)]),
    ];
    let map = route_clearance_profile(&pieces, Travel, obstacle(q, 2)).unwrap();
    let set = map.feasible(StrictlyGreater).unwrap();
    let answer = set.nearest_to(q);
    assert!(matches!(answer, Ok(Some(_))), "非空开段的下确界应为 2 nm");
    let nearest = answer.unwrap().unwrap();
    assert_eq!(nearest.infimum_pair().compare_distance_nm(2).unwrap(), Equal);
    assert!(!nearest.attained());
}

use cosmos_api::{
    ArcClearanceParameter, ArcDirection::{Clockwise, Counterclockwise}, CircleTraversal,
    ClearanceCondition::{AtLeast, Equal as OnLimit, StrictlyLess}, ClearanceParameter, DirectedFragment,
    ErrorCode, RouteDomain::Loop, RouteParameter, RoutePiece::{Arc, Circle, Line}, RoutePosition,
    route_margin_profile, route_nearest_to,
};

fn circle() -> RoutePiece {
    Circle(CircleTraversal { center: p(0, 0), start: p(5, 0), direction: Counterclockwise })
}

fn line_at(piece: u32, n: u32, d: u32) -> RoutePosition {
    RoutePosition { piece, parameter: RouteParameter::Line(ClearanceParameter::from_ratio(n, d).unwrap()) }
}

#[test]
fn real_tie_after_excluded_limit_is_the_witness_and_later_improvement_clears_it() {
    let o = p(0, 0);
    let a = p(-2, 0);
    let path = [
        Line([a, p(-2, 3)]), Line([p(-2, 3), p(2, 3)]),
        Line([p(2, 3), p(2, 0)]), Line([p(2, 0), p(-1, 0)]),
    ];
    for n in [3, 4] {
        let profile = route_clearance_profile(&path[..n], Travel, obstacle(a, 0)).unwrap();
        let set = profile.feasible(StrictlyGreater).unwrap();
        let result = set.nearest_to(o).unwrap().unwrap();
        assert_eq!(result.len(), 1);
        assert!(result.pair_attained() && result.attained());
        assert!(result.get(0).unwrap().is_singleton());
        let pos = if n == 3 { line_at(2, 1, 1) } else { line_at(3, 2, 3) };
        assert!(result.locate(pos).unwrap().is_some());
        assert!(result.locate(line_at(0, 0, 1)).unwrap().is_none());
        assert_eq!(result.infimum_visit().position().piece, pos.piece);
        assert_eq!(result.infimum_pair().compare_distance_nm(if n == 3 { 2 } else { 0 }).unwrap(), Equal);
        assert_eq!(result.locate(line_at(2, 1, 1)).unwrap().is_some(), n == 3);
    }
}

#[test]
fn an_open_constant_interval_is_attained_even_when_the_witness_is_excluded() {
    let path = [circle()];
    let o = p(0, 0);
    let profile = route_clearance_profile(&path, Loop, obstacle(p(5, 0), 0)).unwrap();
    let whole = profile.feasible(AtLeast).unwrap();
    let all = whole.nearest_to(o).unwrap().unwrap();
    assert_eq!(all.len(), 1);
    let v = all.get(0).unwrap();
    assert!(v.is_full_loop() && v.wraps() && v.includes_start() && v.includes_end());
    let cut = profile.feasible(StrictlyGreater).unwrap();
    let nearest = cut.nearest_to(o).unwrap().unwrap();
    assert!(nearest.attained() && !nearest.pair_attained());
    assert_eq!(nearest.infimum_pair().compare_distance_nm(5).unwrap(), Equal);
    let v = nearest.get(0).unwrap();
    assert!(v.wraps() && !v.is_full_loop() && !v.is_singleton());
    assert!(!v.includes_start() && !v.includes_end());
    assert!(nearest.locate(v.start().position()).unwrap().is_none());
    assert!(nearest.locate(v.end().incoming().unwrap()).unwrap().is_none());
    let t = ArcClearanceParameter::from_chart_ratio(1, 1, 3).unwrap();
    assert!(nearest.locate(RoutePosition { piece: 0, parameter: RouteParameter::Circular(t) })
        .unwrap().is_some());
    let excluded = cut.nearest_to(p(6, 0)).unwrap().unwrap();
    assert!(!excluded.attained() && !excluded.pair_attained());
    assert_eq!(excluded.infimum_pair().compare_distance_nm(1).unwrap(), Equal);
    let empty = profile.feasible(StrictlyLess).unwrap();
    assert!(empty.nearest_to(o).unwrap().is_none());
}

#[test]
fn an_interior_radial_minimum_in_the_last_open_cell_does_not_wrap() {
    for direction in [Clockwise, Counterclockwise] {
        let path = [Circle(CircleTraversal { center: p(0, 0), start: p(5, 0), direction })];
        let map = route_clearance_profile(&path, Loop, obstacle(p(0, 0), 1)).unwrap();
        let set = map.feasible(AtLeast).unwrap();
        let nearest = set.nearest_to(p(-3, -4)).unwrap().unwrap();
        let v = nearest.get(0).unwrap();
        assert!(v.is_singleton() && !v.wraps() && v.includes_start() && v.includes_end());
        assert_eq!(v.start().point().compare_nm([-3, -4]).unwrap(), [Equal; 2]);
        assert!(!nearest.locate(v.start().position()).unwrap().unwrap().is_event());
        assert_eq!(nearest.locate(line_at(0, 1, 2)).err().unwrap().code, ErrorCode::ContractMismatch);
    }
}

#[test]
fn mixed_pieces_keep_both_interior_winners_and_recover_the_original_targets() {
    let o = p(0, 0);
    let path = [
        Line([p(-5, 5), p(5, 5)]), Line([p(5, 5), p(15, 10)]),
        Arc(DirectedFragment::Arc { center: [15, 0], start: [15, 10], end: [15, -10],
            direction: Counterclockwise }),
    ];
    let targets = [obstacle(o, 4), obstacle(p(15, 10), 1)];
    let profile = route_margin_profile(&path, Travel, &targets).unwrap();
    let set = profile.feasible(AtLeast).unwrap();
    let nearest = set.nearest_to(o).unwrap().unwrap();
    let free = route_nearest_to(&path, Travel, o).unwrap();
    assert_eq!((nearest.len(), free.len()), (2, 2));
    for (v, w) in nearest.iter().zip(free.iter()) {
        assert!(v.is_singleton());
        assert_eq!(v.start().position().piece, w.start().position().piece);
        assert_eq!(v.start().feet().compare_distance_nm(5).unwrap(), Equal);
        let hit = nearest.locate(w.start().position()).unwrap().unwrap();
        let states = hit.states().unwrap();
        assert_eq!(states.counts().greater(), 2);
        assert!(core::ptr::eq(states.targets(), &targets[..]));
    }
    assert!(nearest.locate(line_at(0, 1, 3)).unwrap().is_none());
    assert!(nearest.get(2).is_none());
}

#[test]
fn a_centered_arc_crosses_the_cut_but_excludes_both_real_limits() {
    let path = [circle()];
    let map = route_clearance_profile(&path, Loop, obstacle(p(5, 0), 6)).unwrap();
    let set = map.feasible(StrictlyLess).unwrap();
    let near = set.nearest_to(p(0, 0)).unwrap().unwrap();
    assert!(near.pair_attained() && near.len() == 1);
    let v = near.get(0).unwrap();
    assert!(v.wraps() && !v.is_full_loop() && !v.includes_start() && !v.includes_end());
    for p in [v.start(), v.end()] {
        assert_eq!(p.point().compare_distance_to(near.infimum_visit().point(), near.reference()).unwrap(), Equal);
        assert!(near.locate(p.position()).unwrap().is_none());
    }
    let seam = map.get(0).unwrap();
    assert!(near.locate(seam.position()).unwrap().is_some());
    assert!(near.locate(seam.incoming().unwrap()).unwrap().is_some());
}

#[test]
fn a_stationary_piece_merges_both_joins_without_merging_independent_visits() {
    let a = p(3, 0);
    let b = p(7, 0);
    let path = [Line([a, b]), Line([b, a]), Line([a; 2])];
    for (domain, count) in [(Travel, 2), (Loop, 1)] {
        let map = route_clearance_profile(&path, domain, obstacle(a, 0)).unwrap();
        let set = map.feasible(OnLimit).unwrap();
        let near = set.nearest_to(p(0, 0)).unwrap().unwrap();
        assert_eq!(near.len(), count);
        let v = near.get(count-1).unwrap();
        assert!(!v.is_singleton() && !v.is_full_loop());
        assert_eq!(v.wraps(), domain == Loop);
        assert_eq!(v.start().incoming().unwrap().piece, 1);
        assert_eq!(v.start().position().piece, 2);
        for pos in [line_at(1, 1, 1), line_at(2, 0, 1), line_at(2, 3, 5)] {
            assert_eq!(near.locate(pos).unwrap().unwrap().position().piece, pos.piece);
        }
    }
}

#[test]
fn a_nested_radical_on_different_pieces_is_one_distance_at_three_visits() {
    let q = p(0, 0);
    let path = [
        Line([p(4, 1), p(0, 1)]), Line([p(0, 1), q]),
        Circle(CircleTraversal { center: p(5, 0), start: q, direction: Counterclockwise }),
    ];
    let ring = ClearanceObstacle {
        support: ClearanceSupport::Circle { center: q, through: p(1, 1) }, threshold_nm: 1,
    };
    // 半径为 √2±1。再加到原点至少 2 nm 的条件，只留下外侧的等号。
    let targets = [ring, obstacle(q, 2)];
    let profile = route_margin_profile(&path, Travel, &targets).unwrap();
    let set = profile.feasible(OnLimit).unwrap();
    let nearest = set.nearest_to(q).unwrap().unwrap();
    assert_eq!(nearest.len(), 3);
    let mut ids = Vec::new();
    for v in nearest.iter() {
        let pos = v.start().position();
        ids.push(pos.piece);
        let state = nearest.locate(pos).unwrap().unwrap().states().unwrap();
        assert_eq!(state.get(0).unwrap().0, Equal);
        assert_eq!(state.get(1).unwrap().0, core::cmp::Ordering::Greater);
    }
    assert_eq!(ids, [0, 2, 2]);
}
