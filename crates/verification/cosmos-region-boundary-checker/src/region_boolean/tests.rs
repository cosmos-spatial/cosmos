use super::{
    InputDomain, SegmentsOnly, WORKING_SET_LIMIT, borrowed_bytes, control_bytes,
    intersect_published_segments, run,
};
use crate::{
    PublishedRegion, PublishedRegionGeometry, arrangement_components_fixture::TOKEN,
    difference_published_segments, union_published_segments,
};
use crate::event_merge_support::{Spec, line, line_points, r};
use crate::fixture::{certify_numbering, circle, with_numbering};
use crate::region_boundary_fixture::with_shapes;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage, Result};
use cosmos_intersection::{ArcDirection, MaterialBooleanOperation::{self, Difference, Intersection, Union}};
use cosmos_numeric::IntegerSign;
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole, Interior};
use cosmos_runtime::{LedgerState, ResourceLedger};

#[path = "setops_tests.rs"]
mod setops;
#[path = "symmetric_difference_tests.rs"]
mod symmetric_difference;
#[path = "arc_tests.rs"]
mod arcs;
#[path = "contact_curve_tests.rs"]
mod contact_curves;
#[path = "dimension_tests.rs"]
mod dimension;
#[path = "isolated_tests.rs"]
mod isolated;
#[path = "ordinary_tests.rs"]
mod ordinary;
#[path = "source_tests.rs"]
mod sources;
#[path = "window_tests.rs"]
mod window;
#[path = "cross_profile_tests.rs"]
mod cross_profile;
#[path = "orthogonal_strip_tests.rs"]
mod orthogonal_strips;
#[path = "separate_cost.rs"]
mod separate_cost;
#[path = "pad_difference_tests.rs"]
mod pad_difference;
#[path = "local_intersection_tests.rs"]
pub(in crate::region_boolean) mod local_intersection;

fn polygon<const N: usize>(vertices: [[i32; 2]; N]) -> [Spec; N] {
    core::array::from_fn(|i| {
        let [x, y] = vertices[i];
        let [u, v] = vertices[(i + 1) % N];
        let (a, b) = (v - y, x - u);
        line([a, b, -(a * x + b * y)], [x, y], [u, v])
    })
}

fn rect(x: i32, y: i32, u: i32, v: i32) -> [Spec; 4] {
    polygon([[x, y], [u, y], [u, v], [x, v]])
}

fn release<const N: usize>(specs: [Spec; N]) -> PublishedRegion {
    let mut output = None;
    with_shapes(specs, [0; N], 0, |checked| {
        with_numbering(checked, |candidate| {
            let verified = certify_numbering(checked, candidate);
            let ledger = ResourceLedger::new(0, 4096, 64 * 1024, 64 * 1024).unwrap();
            output = Some(crate::publish_region(&verified, &ledger, TOKEN).unwrap());
        });
    });
    output.unwrap()
}

type Scalar = (i64, u32);
type Point = [Scalar; 2];

fn point(region: &PublishedRegion, index: usize) -> Point {
    region.point(index).unwrap().0.map(|coordinate| {
        assert!(coordinate.radical().is_none());
        let rational = coordinate.center();
        let unsigned = match rational.numerator_limbs() {
            [] => 0,
            &[word] => i64::from(word),
            _ => panic!("预期测试点的分子至多一个字"),
        };
        let numerator = match rational.sign() {
            IntegerSign::Zero => { assert_eq!(unsigned, 0); 0 }
            IntegerSign::Positive => unsigned,
            IntegerSign::Negative => -unsigned,
        };
        let &[denominator] = rational.denominator_limbs() else { panic!("预期一字分母") };
        (numerator, denominator)
    })
}

fn integral([x, y]: [i32; 2]) -> Point { [(i64::from(x), 1), (i64::from(y), 1)] }

/// 用解析给定的有向坐标环比较全部规范边，并核对左右分量与周期回填。
fn expect_walks(region: &PublishedRegion, expected: &[&[Point]]) {
    let mut result_edges = Vec::new();
    for walk_id in 0..region.walk_count() {
        let walk = region.walk(walk_id).unwrap();
        assert_eq!(region.component(walk.left_component).unwrap().kind, Interior);
        for position in 0..walk.edge_count() {
            let edge_id = walk.edge(position).unwrap();
            let edge = region.edge(edge_id).unwrap();
            assert!(matches!(edge.geometry, PublishedRegionGeometry::Segment { .. }));
            assert_eq!(edge.walk, walk_id);
            assert_eq!(edge.left_component, walk.left_component);
            assert!(matches!(region.component(edge.right_component).unwrap().kind, Exterior | Hole));
            assert_eq!(edge.successor, walk.edge((position + 1) % walk.edge_count()).unwrap());
            result_edges.push(edge.endpoints.map(|index| point(region, index)));
        }
    }
    let mut expected_edges = Vec::new();
    for path in expected {
        for (position, &a) in path.iter().enumerate() {
            expected_edges.push([a, path[(position + 1) % path.len()]]);
        }
    }
    result_edges.sort_unstable();
    expected_edges.sort_unstable();
    assert_eq!(result_edges, expected_edges);
    assert_eq!(region.edge_count(), expected_edges.len());
    assert_eq!(region.walk_count(), expected.len());
    let mut expected_points: Vec<_> = expected.iter().flat_map(|path| path.iter().copied()).collect();
    expected_points.sort_unstable();
    expected_points.dedup();
    let mut actual_points: Vec<_> = (0..region.point_count()).map(|id| point(region, id)).collect();
    actual_points.sort_unstable();
    assert_eq!(actual_points, expected_points);
}

#[test]
fn strict_containment_without_boundary_intersection() {
    let a = release(rect(0, 0, 10, 10));
    let b = release(rect(4, 3, 6, 7));
    let intersection = intersect_published_segments(&a, &b, TOKEN).unwrap();
    expect_walks(&intersection, &[&[[4, 3], [6, 3], [6, 7], [4, 7]].map(integral)]);
    assert_eq!(intersection.component_count(), 2);
}

#[test]
fn disconnected_face_probe_refines_beyond_sixteen_bits() {
    fn rational_left(denominator: u32, bottom: i32, right: i32, top: i32) -> [Spec; 4] {
        let x = r(1, denominator);
        let points = [[x, r(bottom, 1)], [r(right, 1), r(bottom, 1)],
            [r(right, 1), r(top, 1)], [x, r(top, 1)]];
        let carriers = [[(0, 1), (1, 1), (-bottom, 1)], [(1, 1), (0, 1), (-right, 1)],
            [(0, 1), (1, 1), (-top, 1)], [(1, 1), (0, 1), (-1, denominator)]];
        core::array::from_fn(|i| line_points(carriers[i], points[i], points[(i + 1) % 4]))
    }
    // 两条不相交的左边相距 1/(32766·32767)，其相同的纵投影下不能靠粗窗隔离。
    let a = release(rational_left(32767, 0, 5, 10));
    let b = release(rational_left(32766, 3, 3, 7));
    let intersection = intersect_published_segments(&a, &b, TOKEN).unwrap();
    expect_walks(&intersection, &[&[[(1, 32766), (3, 1)], integral([3, 3]),
        integral([3, 7]), [(1, 32766), (7, 1)]]]);
}

#[test]
fn only_points_only_edges_and_empty_inputs_have_no_area() {
    let a = release(rect(0, 0, 2, 2));
    for b in [release(rect(2, 2, 3, 3)), release(rect(2, 0, 3, 2)), release(rect(4, 4, 5, 5)), release([])] {
        for (left, right) in [(&a, &b), (&b, &a)] {
            let intersection = intersect_published_segments(left, right, TOKEN).unwrap();
            expect_walks(&intersection, &[]);
            assert_eq!(intersection.component_count(), 1);
            let exterior = intersection.component(0).unwrap();
            assert_eq!(exterior.kind, Exterior);
            assert_eq!(exterior.member_count(), 0);
        }
    }
    let empty = release([]);
    let empty_pair = intersect_published_segments(&empty, &empty, TOKEN).unwrap();
    expect_walks(&empty_pair, &[]);
    assert_eq!(empty_pair.component_count(), 1);
}

#[test]
fn coincident_same_side_boundaries_are_emitted_once() {
    let a = release(rect(0, 0, 3, 3));
    let b = release(rect(1, 0, 4, 3));
    let intersection = intersect_published_segments(&a, &b, TOKEN).unwrap();
    expect_walks(&intersection, &[&[[1, 0], [3, 0], [3, 3], [1, 3]].map(integral)]);
    let same_handle = intersect_published_segments(&a, &a, TOKEN).unwrap();
    expect_walks(&same_handle, &[&[[0, 0], [3, 0], [3, 3], [0, 3]].map(integral)]);
}

#[test]
fn both_components_and_clockwise_hole_are_preserved() {
    let hole = [[2, 2], [2, 5], [5, 5], [5, 2]];
    let [outer, inner, separate] = [rect(0, 0, 12, 12), polygon(hole), rect(20, 0, 24, 4)];
    let specs: [Spec; 12] = core::array::from_fn(|i| [outer, inner, separate][i / 4][i % 4]);
    let a = release(specs);
    let b = release(rect(1, -1, 22, 13));
    let intersection = intersect_published_segments(&a, &b, TOKEN).unwrap();
    expect_walks(&intersection, &[
        &[[1, 0], [12, 0], [12, 12], [1, 12]].map(integral),
        &[[20, 0], [22, 0], [22, 4], [20, 4]].map(integral),
        &hole.map(integral),
    ]);
    let labels: Vec<_> = (0..intersection.component_count())
        .map(|i| intersection.component(i).unwrap().kind).collect();
    assert_eq!(labels, [Exterior, Interior, Interior, Hole]);
    let hole = intersection.component(3).unwrap();
    assert_eq!(hole.member_count(), 4);
    for edge in hole.members() {
        assert_eq!(intersection.edge(edge).unwrap().right_component, 3);
    }
    let contained_in_hole = release(rect(3, 3, 4, 4));
    let empty = intersect_published_segments(&a, &contained_in_hole, TOKEN).unwrap();
    expect_walks(&empty, &[]);
}

#[test]
fn exact_chained_result_survives_previous_inputs_and_workspace() {
    let prior = {
        let a = release(polygon([[0, 0], [3, 0], [0, 2]]));
        let b = release(rect(1, -1, 4, 3));
        intersect_published_segments(&a, &b, TOKEN).unwrap()
    };
    expect_walks(&prior, &[&[integral([1, 0]), integral([3, 0]), [(1, 1), (4, 3)]]]);
    let final_region = {
        let c = release(rect(-1, 1, 4, 3));
        intersect_published_segments(&prior, &c, TOKEN).unwrap()
    };
    drop(prior);
    expect_walks(&final_region, &[&[integral([1, 1]), [(3, 2), (1, 1)], [(1, 1), (4, 3)]]]);
}

#[test]
fn curved_inputs_are_a_domain_error_even_against_empty() {
    let exact_circle = release(circle(0, 2, ArcDirection::Counterclockwise));
    let empty = release([]);
    type Apply = fn(&PublishedRegion, &PublishedRegion, CancellationToken<'_>) -> Result<PublishedRegion>;
    let operations: [Apply; 3] = [intersect_published_segments, union_published_segments, difference_published_segments];
    let cancelled = CancellationState::new();
    cancelled.request_cancel();
    for apply in operations {
        for (left, right) in [(&exact_circle, &empty), (&empty, &exact_circle)] {
            let error = apply(left, right, TOKEN).err().unwrap();
            assert_eq!(error.code, ErrorCode::ContractMismatch);
            assert_eq!(error.stage, Some(ErrorStage::InputValidation));
            let error = apply(left, right, cancelled.token()).err().unwrap();
            assert_eq!(error.code, ErrorCode::Cancelled);
        }
    }
}

#[test]
fn budget_and_final_cancellation_release_all_temporary_and_prepared_charges() {
    let a = release(rect(0, 0, 4, 4));
    let b = release(rect(-1, 1, 2, 3));
    for operation in [Intersection, Union, Difference] {
        let result = check_budget_and_cancellation([&a, &b], operation, SegmentsOnly);
        if operation == Intersection {
            expect_walks(&result, &[&[[0, 1], [2, 1], [2, 3], [0, 3]].map(integral)]);
        }
    }
}

fn check_budget_and_cancellation(
    inputs: [&PublishedRegion; 2],
    operation: MaterialBooleanOperation,
    domain: InputDomain,
) -> PublishedRegion {
    let [a, b] = inputs;
    let borrowed = borrowed_bytes(a, b).unwrap();
    let exit = control_bytes(domain).unwrap();
    let fixed = borrowed + exit;
    let ledger = ResourceLedger::new(borrowed, exit, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let success = ResourceLedger::new(borrowed, exit, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let result = run(inputs, operation, domain, &success, TOKEN, || {}).unwrap();
    let allocation = result.borrowed_bytes().unwrap() - core::mem::size_of::<PublishedRegion>() as u64;
    assert_eq!(success.snapshot().state, LedgerState::ClosedWithResult);
    assert_eq!(success.snapshot().used, exit + allocation);
    let limit = success.snapshot().high_water - 1;
    let tight = ResourceLedger::new(borrowed, exit, limit, limit).unwrap();
    let error = run(inputs, operation, domain, &tight, TOKEN, || panic!("预算不足可到达提交")).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    let snapshot = tight.snapshot();
    assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, exit, 0));
    assert!(snapshot.high_water > fixed);

    let cancellation = CancellationState::new();
    let error = run(inputs, operation, domain, &ledger, cancellation.token(), || {
        let snapshot = ledger.snapshot();
        assert_eq!((snapshot.state, snapshot.pending), (LedgerState::Open, 0));
        assert_eq!(snapshot.used, exit + allocation);
        assert!(snapshot.high_water > borrowed + snapshot.used);
        cancellation.request_cancel();
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::Cancelled);
    let snapshot = ledger.snapshot();
    assert_eq!((snapshot.state, snapshot.used, snapshot.pending), (LedgerState::Sealed, exit, 0));

    result
}
