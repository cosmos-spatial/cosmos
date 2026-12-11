mod support;
use support::*;

#[path = "annular_pad/publication.rs"]
mod publication;

#[path = "annular_pad/reinput.rs"]
mod reinput;

use arrangement_components_fixture::TOKEN;
use cosmos_intersection::{
    ArcDirection::{self, Clockwise as CW, Counterclockwise as CCW},
    ArrangementMaterial, ContourClosure::{Closed, Open}, ContourInput, ExactPoint,
    FragmentIntersectionComponent::Point, FragmentIntersectionPoint::{Constructed, Input},
    MaterialMember::{Inside, Outside}, PointPosition::Interior, PrimitiveFragment,
    SourceDirection::{Forward, Reverse}, fragment_pair_capacity, fragment_pair_intersection,
};
use cosmos_numeric::{IntegerSign, QuadraticBranch, RationalRef};
use cosmos_pointset::{RawPoint32, create_point_set_i32};
use event_merge_support::{
    Scalar, fragments, line, p,
    overlap::{segment::{common::compare, q}, with_points},
};
use fixture::circle;
use region_boundary_fixture::with_checked;
use std::cmp::Ordering::{self, Equal, Greater, Less};

const QUERY_CONTOUR: usize = 2;
const QUERY_START: [i32; 2] = [-3, -3];
const QUERY_END: [i32; 2] = [3, 3];

#[test]
fn annular_pad_agrees_across_published_dimensions() {
    let anchors = {
        let raw = [RawPoint32::new(2, 0), RawPoint32::new(-1, 0), RawPoint32::new(-2, 0),
            RawPoint32::new(1, 0), RawPoint32::new(2, 0)];
        create_point_set_i32(&raw).unwrap()
    };
    let [outer_a, outer_b] = circle(0, 2, CCW);
    let [inner_a, inner_b] = circle(0, 1, CW);
    let (cuts, support, region) = fragments(
        [outer_a, outer_b, inner_a, inner_b, line([1, -1, 0], QUERY_START, QUERY_END)],
        |input| {
            let contours = [
                ContourInput { fragments: &input[..2], closure: Closed },
                ContourInput { fragments: &input[2..4], closure: Closed },
                ContourInput { fragments: &input[4..], closure: Open },
            ];
            let cuts = query_original_arcs(&contours);
            let support = publication::publish_support(&contours[..QUERY_CONTOUR]);
            let mut region = None;
            with_checked(&contours, &[0, 0, 1], 0, |checked| {
                assert_arrangement(checked.material(), &cuts);
                region = Some(publication::publish_checked_region(checked));
            });
            (cuts, support, region.unwrap())
        },
    );

    // 此处原始轮廓、各阶段借用缓冲和发布账目均已结束。
    let expected = [
        q((0, 1), false, (2, 1)),
        q((0, 1), false, (1, 2)),
        q((0, 1), true, (1, 2)),
        q((0, 1), true, (2, 1)),
    ];
    for ((cut, expected), contour) in cuts.iter().zip(expected).zip([0, 1, 1, 0]) {
        assert_eq!(compare_points(cut.point, [expected; 2]), Equal);
        assert_eq!(cut.circle_contour, contour);
    }
    let anchors = anchors.iter().map(|pt| [pt.x(), pt.y()]).collect::<Vec<_>>();
    assert_eq!(anchors, [[-2, 0], [-1, 0], [1, 0], [2, 0]]);
    publication::assert_support(&support, &anchors, &cuts);
    publication::assert_region(&region, &anchors, &cuts);
}

struct Cut {
    point: [Scalar; 2],
    circle_contour: usize,
    circle_fragment: usize,
}

fn query_original_arcs(contours: &[ContourInput<'_, '_, '_>]) -> [Cut; 4] {
    let query = contours[QUERY_CONTOUR].fragments[0];
    let mut cuts = Vec::new();
    for (circle_contour, contour) in contours[..QUERY_CONTOUR].iter().enumerate() {
        for (circle_fragment, &arc) in contour.fragments.iter().enumerate() {
            let PrimitiveFragment::Arc { circle, endpoints, direction } = arc else {
                panic!("焊盘轮廓应由原始半圆组成")
            };
            assert_eq!([circle.h, circle.k].map(copy_rational_ref), [(0, 1); 2]);
            let [[x, y], end] = endpoints.map(|point| [point.x, point.y].map(|coordinate| {
                assert!(coordinate.radicand().is_none());
                let (n, d) = copy_rational_ref(coordinate.center());
                assert_eq!(d, 1);
                n
            }));
            let radius = [2, 1][circle_contour];
            assert_eq!(copy_rational_ref(circle.radius_squared), (radius * radius, 1));
            assert!(x == 0 && (y == radius || y == -radius));
            assert_eq!(end, [0, -y]);

            let point = query_one(query, arc);
            assert_half_circle_hit([x, y], direction, point);
            cuts.push(Cut { point, circle_contour, circle_fragment });
        }
    }
    cuts.sort_by(|a, b| compare_points(a.point, b.point));
    cuts.try_into().ok().expect("应有四个实际查询结果")
}

fn query_one(query: PrimitiveFragment<'_, '_, '_>, arc: PrimitiveFragment<'_, '_, '_>) -> [Scalar; 2] {
    let cap = fragment_pair_capacity(query, arc, 16, 16).unwrap();
    let mut output = vec![0; cap.output_layout().capacity()];
    let hits = fragment_pair_intersection(
        query, arc, &mut vec![0; cap.workspace_layout().capacity()], &mut output, &cap, TOKEN,
    ).unwrap();
    assert_eq!(hits.len(), 1, "每半圆与闭斜线段恰有一次普通交");
    let Some(Point(Constructed(point))) = hits.get(0) else {
        panic!("异载体普通交应返回实际构造的精确点")
    };
    copy_constructed_point(point)
}

fn assert_arrangement(material: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>, cuts: &[Cut; 4]) {
    assert_eq!((material.contour_owners(), material.input_count(), material.input()), (&[0, 0, 1][..], 2, Some(0)));
    let skeleton = material.faces().components();
    let events = skeleton.rotation().events();
    assert_eq!(events.contour_closure(QUERY_CONTOUR), Some(Open));
    let mut chain = Vec::new();
    for atom in 0..events.edge_count() {
        let mut sources = events.edge_sources(atom).unwrap();
        let (source, direction) = sources.next().unwrap();
        assert!(sources.next().is_none());
        let source = events.source(source).unwrap();
        if source.contour() == QUERY_CONTOUR {
            assert_eq!(source.fragment_index(), 0);
            assert!(matches!(direction, Forward));
            chain.push((events.edge(atom).unwrap().endpoints(), atom));
        } else {
            // 沿各圆轮廓原方向读半边，外圈和孔边都把铜区置于左侧。
            for child in skeleton.subedges(atom).unwrap() {
                let half = 2 * child + usize::from(matches!(direction, Reverse));
                assert_eq!(material.half_edge_members(half), Some([Inside, Outside]));
            }
        }
    }
    assert_eq!(chain.len(), 5);
    // 同一事件批按精确字典序编号，查询线上这也就是沿正向的参数顺序。
    chain.sort_by_key(|&(endpoints, _)| endpoints);
    let first = chain[0].0[0];
    let last = chain[4].0[1];
    let vertex = |id| match events.point(id).unwrap() {
        Constructed(value) => copy_constructed_point(value),
        Input(value) => [value.x, value.y].map(|coordinate| {
            assert!(coordinate.radicand().is_none(), "本例所有原始端点均为整纳米");
            Scalar { center: copy_rational_ref(coordinate.center()), radical: None }
        }),
    };
    assert_eq!(compare_points(vertex(first), p(QUERY_START)), Equal);
    assert_eq!(compare_points(vertex(last), p(QUERY_END)), Equal);
    for (i, cut) in cuts.iter().enumerate() {
        let id = chain[i].0[1];
        assert_eq!(id, chain[i + 1].0[0]);
        assert_eq!(compare_points(vertex(id), cut.point), Equal);
        let mut sources: Vec<_> = events.point_sources(id).unwrap()
            .map(|(source, position)| {
                let source = events.source(source).unwrap();
                assert_eq!(position, Interior);
                (source.contour(), source.fragment_index())
            }).collect();
        sources.sort_unstable();
        assert_eq!(sources, [(cut.circle_contour, cut.circle_fragment), (QUERY_CONTOUR, 0)]);
    }

    for (([a, b], atom), sample) in chain.into_iter().zip([-2, -1, 0, 1, 2]) {
        let sample_point = p([sample; 2]);
        assert_eq!(compare_points(vertex(a), sample_point), Less);
        assert_eq!(compare_points(sample_point, vertex(b)), Less);
        // 实际端点及其来源已对上。每个开间连续且没有其他圆边界，以内部有理样点判参照。
        let expected = if (1..=4).contains(&(2 * sample * sample)) { Inside } else { Outside };
        assert_eq!(material.atom_delta(atom), Some(0));
        let children = skeleton.subedges(atom).unwrap();
        assert_eq!(children.len(), 1);
        for half in [2 * children.start, 2 * children.start + 1] {
            assert_eq!(material.half_edge_members(half), Some([expected; 2]));
        }
        if expected == Inside {
            let [left, right] = material.faces().half_edge_faces(2 * children.start).unwrap();
            assert_ne!(left, right, "查询线两侧可以是不同的真面，同时都属于材料");
        }
    }
}

fn compare_points(a: [Scalar; 2], b: [Scalar; 2]) -> Ordering {
    let [ax, ay] = a;
    let [bx, by] = b;
    with_points([ax, ay, bx, by, ax, ay, bx, by], |[a, b, ..]| {
        compare(a.x, b.x, 256).then_with(|| compare(a.y, b.y, 256))
    })
}

fn assert_half_circle_hit(start: [i32; 2], direction: ArcDirection, point: [Scalar; 2]) {
    let expected = match direction { CCW => Greater, CW => Less };
    assert_eq!(axis_cross_sign(start, point), expected, "交点须在当前有向半圆内");
}

// 本例各圆已核对以原点为圆心。轴极点向量与交点向量的叉积只需精确比较一个坐标与零。
fn axis_cross_sign(axis: [i32; 2], point: [Scalar; 2]) -> Ordering {
    let (coordinate, positive_factor) = match axis {
        [x, 0] if x != 0 => (point[1], x > 0),
        [0, y] if y != 0 => (point[0], y < 0),
        _ => panic!("本例的弧端须为圆的轴极点"),
    };
    let zero = p([0, 0]);
    let sign = compare_points([coordinate, zero[1]], zero);
    if positive_factor { sign } else { sign.reverse() }
}

fn copy_constructed_point(point: &ExactPoint<'_>) -> [Scalar; 2] {
    [point.x(), point.y()].map(|coordinate| {
        let (center, radical) = coordinate.components();
        Scalar { center: copy_rational_ref(center), radical: radical.map(|(branch, b)| {
            let positive = match branch {
                QuadraticBranch::Positive => true,
                QuadraticBranch::Negative => false,
            };
            (positive, copy_rational_ref(b))
        }) }
    })
}

fn copy_rational_ref(value: &RationalRef<'_, '_>) -> (i32, u32) {
    let n = value.numerator();
    copy_small_rational(n.sign(), n.magnitude().limbs(), value.denominator().limbs())
}

// 仅本例使用的小值适配。完整核对符号、分母和幅值宽度，保留精确值。
fn copy_small_rational(sign: IntegerSign, numerator: &[u32], denominator: &[u32]) -> (i32, u32) {
    let n = match (sign, numerator) {
        (IntegerSign::Zero, []) => 0,
        (IntegerSign::Positive, &[n]) if n != 0 => i32::try_from(n).unwrap(),
        (IntegerSign::Negative, &[n]) if n != 0 => i32::try_from(-i64::from(n)).unwrap(),
        _ => panic!("本例的有理数符号或分子幅值不符"),
    };
    let &[d] = denominator else { panic!("本例的分母必须恰占一个字") };
    assert_ne!(d, 0);
    (n, d)
}
