use super::{
    Cut, QUERY_END, QUERY_START, TOKEN, assert_half_circle_hit, axis_cross_sign, compare_points,
    copy_small_rational, query_one,
};
use crate::{
    canonical_support_fixture::support,
    event_merge_support::{fragments, line},
    fixture::{certify_numbering, with_numbering},
    fragment_candidates_support::with_measured_candidates,
};
use cosmos_intersection::{
    ArcDirection::{self, Clockwise as CW, Counterclockwise as CCW},
    ContourClosure::Closed, ContourInput, FragmentInputLimbs, SourceDirection::{Forward, Reverse},
};
use cosmos_region_boundary::RegionComponentKind::{self, Exterior, Hole, Interior};
use cosmos_region_boundary_checker::{
    PublishedRegion, PublishedRegionGeometry::Arc, RegionRational, publish_region,
    region_publication_allocation_bytes,
};
use cosmos_runtime::ResourceLedger;
use cosmos_support_checker::{
    CheckedArrangementRegion, PublishedSupport, SupportCarrier::Circle, SupportPoint, SupportRational,
    publish_canonical_support, support_publication_allocation_bytes,
};
use std::cmp::Ordering::{Equal, Greater, Less};

pub(super) fn publish_support(contours: &[ContourInput<'_, '_, '_>]) -> PublishedSupport {
    let mut result = None;
    with_measured_candidates(contours, TOKEN, |batch| support(contours, |candidate| {
        let peak = support_publication_allocation_bytes(candidate, batch, TOKEN).unwrap();
        let ledger = ResourceLedger::new(0, 0, peak, peak).unwrap();
        result = Some(publish_canonical_support(candidate, batch, &ledger, TOKEN).unwrap());
    })).unwrap();
    result.unwrap()
}

pub(super) fn publish_checked_region(
    checked: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
) -> PublishedRegion {
    let mut result = None;
    with_numbering(checked, |candidate| {
        let boundary = certify_numbering(checked, candidate);
        let peak = region_publication_allocation_bytes(&boundary, TOKEN).unwrap();
        let ledger = ResourceLedger::new(0, 0, peak, peak).unwrap();
        result = Some(publish_region(&boundary, &ledger, TOKEN).unwrap());
    });
    result.unwrap()
}

pub(super) fn assert_support(support: &PublishedSupport, anchors: &[[i32; 2]], cuts: &[Cut; 4]) {
    assert_eq!((support.contour_count(), support.source_count()), (2, 4));
    assert_eq!(support.edge_count(), 4);
    let points: Vec<_> = (0..support.point_count())
        .map(|id| support_integer_point(support.point(id).unwrap()))
        .collect();
    assert_same_anchors(&points, anchors);

    let mut seen_cuts = [false; 4];
    let mut starts = [Vec::new(), Vec::new()];
    for id in 0..support.edge_count() {
        let edge = support.edge(id).unwrap();
        let Circle { h, k, radius_squared } = edge.carrier else { panic!("一维焊盘支撑应为圆弧") };
        let carrier = [h, k, radius_squared].map(support_integer);
        let contour = circle_contour(carrier);
        let endpoints = edge.endpoints.map(|point| points[point]);
        starts[contour].push(assert_half_circle(carrier, endpoints));
        let cut = &cuts[match_cut(
            support.edge_input(id, TOKEN).unwrap(), contour, endpoints[0], CCW, cuts, &mut seen_cuts,
        )];

        assert_eq!(edge.subinterval_count(), 2);
        let radius = [2, 1][contour];
        let axis_points = [[-radius, 0], [0, -radius], [radius, 0], [0, radius]];
        let mut previous_end = endpoints[0];
        let mut seen_fragments = [false; 2];
        let mut hit_fragment = None;
        for part in 0..edge.subinterval_count() {
            let piece = support.subinterval(id, part).unwrap();
            let [a, b] = piece.endpoints.map(support_integer_point);
            assert_eq!(a, previous_end);
            assert!(axis_points.contains(&b));
            // 两个相邻轴极点之间的逆时针子区间恰占一象限。
            assert_eq!(a[0] * b[1] - a[1] * b[0], radius * radius);
            previous_end = b;

            let claims = piece.sources().collect::<Vec<_>>();
            assert_eq!(claims.len(), 1);
            let (source_id, direction) = claims[0];
            let source = support.source(source_id).unwrap();
            assert_eq!(source.contour, contour);
            assert_eq!(source.closure, Closed);
            assert_eq!(source.previous, source.next);
            let other_id = source.next.unwrap();
            assert_ne!(other_id, source_id);
            let other = support.source(other_id).unwrap();
            assert_eq!(other.contour, contour);
            assert_ne!(other.fragment, source.fragment);
            assert_eq!(other.next, Some(source_id));
            assert!(matches!((contour, direction), (0, Forward) | (1, Reverse)));
            assert!(!std::mem::replace(&mut seen_fragments[source.fragment], true));
            if axis_cross_sign(a, cut.point) == Greater && axis_cross_sign(b, cut.point) == Less {
                assert!(hit_fragment.replace(source.fragment).is_none());
            }
        }
        assert_eq!(previous_end, endpoints[1]);
        assert_eq!(seen_fragments, [true; 2]);
        assert_eq!(hit_fragment, Some(cut.circle_fragment), "命中象限须保留原始片段来源");
    }
    assert_eq!(seen_cuts, [true; 4]);
    for (mut starts, radius) in starts.into_iter().zip([2, 1]) {
        starts.sort_unstable();
        assert_eq!(starts, [-radius, radius], "两条正向半圆从相反极点首尾相接");
    }
}

pub(super) fn assert_region(region: &PublishedRegion, anchors: &[[i32; 2]], cuts: &[Cut; 4]) {
    assert_eq!((region.edge_count(), region.walk_count(), region.component_count()), (4, 2, 3));
    let points: Vec<_> = (0..region.point_count()).map(|id| {
        region.point(id).unwrap().0.map(|value| {
            assert!(value.radical().is_none());
            region_integer(value.center())
        })
    }).collect();
    assert_same_anchors(&points, anchors);

    let component = |kind: RegionComponentKind| {
        let ids: Vec<_> = (0..region.component_count())
            .filter(|&id| region.component(id).unwrap().kind == kind)
            .collect();
        assert_eq!(ids.len(), 1);
        ids[0]
    };
    let (interior, exterior, hole) = (component(Interior), component(Exterior), component(Hole));
    assert_eq!(region.component(interior).unwrap().members().collect::<Vec<_>>(), [0, 1]);

    let mut seen_cuts = [false; 4];
    let mut seen_edges = [false; 4];
    let mut seen_circles = [false; 2];
    let mut right_edges = [Vec::new(), Vec::new()];
    for id in 0..region.walk_count() {
        let walk = region.walk(id).unwrap();
        assert_eq!(walk.left_component, interior);
        let edges: Vec<_> = walk.edges().collect();
        assert_eq!(edges.len(), 2);
        let mut walk_contour = None;
        for (&edge_id, &next_id) in edges.iter().zip(edges.iter().cycle().skip(1)) {
            assert!(!std::mem::replace(&mut seen_edges[edge_id], true));
            let edge = region.edge(edge_id).unwrap();
            let next = region.edge(next_id).unwrap();
            assert_eq!((edge.walk, edge.successor, edge.left_component), (id, next_id, interior));
            assert_eq!(edge.endpoints[1], next.endpoints[0]);
            let Arc { h, k, radius_squared, direction } = edge.geometry else {
                panic!("查询线不能进入二维焊盘边界")
            };
            let carrier = [h, k, radius_squared].map(region_integer);
            let contour = circle_contour(carrier);
            assert_eq!(*walk_contour.get_or_insert(contour), contour);
            assert_eq!(edge.right_component, [exterior, hole][contour]);
            assert!(matches!((contour, direction), (0, CCW) | (1, CW)));
            let endpoints = edge.endpoints.map(|point| points[point]);
            assert_half_circle(carrier, endpoints);
            match_cut(
                region.edge_input(edge_id, TOKEN).unwrap(), contour, endpoints[0], direction, cuts, &mut seen_cuts,
            );
            right_edges[contour].push(edge_id);
        }
        assert!(!std::mem::replace(&mut seen_circles[walk_contour.unwrap()], true));
    }
    assert_eq!(seen_cuts, [true; 4]);
    assert_eq!(seen_edges, [true; 4]);
    assert_eq!(seen_circles, [true; 2]);
    for (id, mut from_edges) in [exterior, hole].into_iter().zip(right_edges) {
        from_edges.sort_unstable();
        assert_eq!(region.component(id).unwrap().members().collect::<Vec<_>>(), from_edges);
    }
}

fn assert_same_anchors(points: &[[i32; 2]], anchors: &[[i32; 2]]) {
    let mut points = points.to_vec();
    points.sort_unstable();
    assert_eq!(points, anchors);
}

fn circle_contour(carrier: [i32; 3]) -> usize {
    match carrier {
        [0, 0, 4] => 0,
        [0, 0, 1] => 1,
        _ => panic!("圆载体应来自本例的外边或孔边"),
    }
}

fn assert_half_circle(carrier: [i32; 3], endpoints: [[i32; 2]; 2]) -> i32 {
    let radius = [2, 1][circle_contour(carrier)];
    let [[x, y], end] = endpoints;
    assert_eq!(y, 0);
    assert!(x == -radius || x == radius);
    assert_eq!(end, [-x, 0]);
    x
}

// 以独立的轴向叉积核对生产再输入经普通交返回的半圆归属。
fn match_cut(
    edge: FragmentInputLimbs<'_>, contour: usize, from: [i32; 2], direction: ArcDirection,
    cuts: &[Cut; 4], seen: &mut [bool; 4],
) -> usize {
    let mut workspace = vec![0; edge.reborrow_workspace_layout(TOKEN).unwrap().capacity()];
    let reborrowed = edge.reborrow(&mut workspace, TOKEN).unwrap();
    let view = reborrowed.view(&mut workspace, TOKEN).unwrap();
    let actual = fragments([line([1, -1, 0], QUERY_START, QUERY_END)], |[query]| {
        query_one(query, view.fragment())
    });
    assert_half_circle_hit(from, direction, actual);
    let matches: Vec<_> = cuts.iter().enumerate().filter(|(_, cut)| {
        compare_points(cut.point, actual) == Equal
    }).collect();
    assert_eq!(matches.len(), 1, "实际闭弧须命中唯一原切点");
    let (index, cut) = matches[0];
    assert_eq!(cut.circle_contour, contour);
    assert!(!std::mem::replace(&mut seen[index], true), "闭弧重复收取同一切点");
    index
}

fn support_integer_point(value: SupportPoint<'_>) -> [i32; 2] {
    value.0.map(|coordinate| {
        assert!(coordinate.radical().is_none());
        support_integer(coordinate.center())
    })
}

fn support_integer(value: SupportRational<'_>) -> i32 {
    let (n, d) = copy_small_rational(value.sign(), value.numerator_limbs(), value.denominator_limbs());
    assert_eq!(d, 1);
    n
}

fn region_integer(value: RegionRational<'_>) -> i32 {
    let (n, d) = copy_small_rational(value.sign(), value.numerator_limbs(), value.denominator_limbs());
    assert_eq!(d, 1);
    n
}
