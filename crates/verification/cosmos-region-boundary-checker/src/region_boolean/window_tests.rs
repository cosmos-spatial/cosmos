use super::{InputDomain::LineArc, Intersection, TOKEN, WORKING_SET_LIMIT, borrowed_bytes, control_bytes, rect, release, run};
use crate::{PublishedRegion, PublishedRegionGeometry::{Arc, Segment}, boolean_published_regions,
    event_merge_support::{Spec, arc, line}, publication::window, publish_raw_directed_region};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{ArcDirection::{Clockwise, Counterclockwise}, ContourClosure::Closed, ContourInput};
use cosmos_numeric::{IntegerSign, QuadraticBranch::Negative};
use cosmos_runtime::{LedgerState, ResourceLedger};

fn segment(a: [i32; 2], b: [i32; 2]) -> Spec {
    let [x, y] = a;
    let [u, v] = b;
    let (p, q) = (v - y, x - u);
    line([p, q, -p * x - q * y], a, b)
}

fn mixed() -> PublishedRegion {
    let specs = [
        segment([-5, -8], [30, -8]), segment([30, -8], [30, 0]), segment([30, 0], [23, 0]),
        arc([17, 0, 36], [23, 0], [11, 0], Counterclockwise), segment([11, 0], [8, 0]),
        segment([8, 0], [3, 5]), segment([3, 5], [-2, -1]),
        segment([-2, -1], [-5, -1]), segment([-5, -1], [-5, -8]),
    ];
    crate::event_merge_support::fragments(specs, |fragments| {
        publish_raw_directed_region(&[ContourInput { fragments: &fragments, closure: Closed }], TOKEN).unwrap()
    })
}

fn fixed() -> u64 { control_bytes(LineArc).unwrap().max(window::control_bytes().unwrap()) }

fn ledger([a, b]: [&PublishedRegion; 2]) -> ResourceLedger {
    ResourceLedger::new(borrowed_bytes(a, b).unwrap(), fixed(), WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap()
}

fn generic(a: &PublishedRegion, b: &PublishedRegion) -> PublishedRegion {
    run([a, b], Intersection, LineArc, &ledger([a, b]), TOKEN, || {}).unwrap()
}

pub(super) fn assert_same(a: &PublishedRegion, b: &PublishedRegion) {
    use crate::RegionRational;
    let scalar = |value: RegionRational<'_>| {
        let magnitude = |limbs: &[u32]| limbs.iter().rev().fold(0i128, |n, &word| (n << 32) + i128::from(word));
        let numerator = magnitude(value.numerator_limbs());
        let signed = if matches!(value.sign(), IntegerSign::Negative) { -numerator } else { numerator };
        (signed, magnitude(value.denominator_limbs()))
    };
    let geometry = |value| match value {
        Segment { a, b, c } => (0, [a, b, c].map(scalar)),
        Arc { h, k, radius_squared, direction } => {
            (if matches!(direction, Clockwise) { 1 } else { 2 }, [h, k, radius_squared].map(scalar))
        }
    };
    assert_eq!((a.point_count(), a.edge_count(), a.walk_count(), a.component_count()),
        (b.point_count(), b.edge_count(), b.walk_count(), b.component_count()));
    for i in 0..a.point_count() {
        let exact = |r: &PublishedRegion| r.point(i).unwrap().0.map(|c| {
            (scalar(c.center()), c.radical().map(|(branch, b)| (matches!(branch, Negative), scalar(b))))
        });
        assert_eq!(exact(a), exact(b), "稳定点 {i}");
    }
    for i in 0..a.edge_count() {
        let x = a.edge(i).unwrap();
        let y = b.edge(i).unwrap();
        let key = |edge: &crate::PublishedRegionEdge<'_>| (edge.endpoints, edge.walk, edge.successor, edge.left_component, edge.right_component);
        assert_eq!(key(&x), key(&y), "稳定边 {i}");
        let ((tx, gx), (ty, gy)) = (geometry(x.geometry), geometry(y.geometry));
        assert_eq!(tx, ty);
        if tx == 0 {
            let pivot = gx.iter().position(|&(n, _)| n != 0).unwrap();
            let (xn, xd) = gx[pivot];
            let (yn, yd) = gy[pivot];
            for ((u, v), (p, q)) in gx.into_iter().zip(gy) {
                assert_eq!(u * yn * q * xd, p * xn * v * yd, "有向稳定边 {i} 的载体");
            }
        } else {
            assert_eq!(gx, gy, "稳定弧 {i} 的载体");
        }
    }
    for i in 0..a.walk_count() {
        let x = a.walk(i).unwrap();
        let y = b.walk(i).unwrap();
        assert_eq!(x.left_component, y.left_component);
        assert!(x.edges().eq(y.edges()), "稳定游走 {i}");
    }
    for i in 0..a.component_count() {
        let x = a.component(i).unwrap();
        let y = b.component(i).unwrap();
        assert!(x.kind == y.kind && x.members().eq(y.members()), "稳定分量 {i}");
    }
}

#[test]
fn window_mixed_line_and_arc_match_general_numbering_and_chain() {
    let shape = mixed();
    let bounds = release(rect(-7, 2, 32, 10));
    let inputs = [&shape, &bounds];
    let account = ledger(inputs);
    assert!(window::prepare(inputs, &account, TOKEN, |_| {}).unwrap().is_some(), "夹具必须实际命中专用路径");
    assert_eq!(crate::intersect_published_segments(&shape, &bounds, TOKEN).err().unwrap().code, ErrorCode::ContractMismatch);
    let expected = generic(&shape, &bounds);
    let actual = boolean_published_regions(&shape, &bounds, Intersection, TOKEN).unwrap();
    let swapped = boolean_published_regions(&bounds, &shape, Intersection, TOKEN).unwrap();
    assert_eq!((actual.point_count(), actual.walk_count()), (5, 2));
    assert_same(&actual, &expected);
    assert_same(&swapped, &expected);
    drop((shape, bounds, account));

    let next = release(rect(17, 2, 30, 10));
    let chained = boolean_published_regions(&actual, &next, Intersection, TOKEN).unwrap();
    let reference = generic(&expected, &next);
    drop((actual, next, expected));
    assert_eq!(chained.walk_count(), 1);
    assert_same(&chained, &reference);
}

#[test]
fn window_rationalized_circle_root_and_critical_fallbacks() {
    let semicircle = release([
        line([0, 1, 0], [-5, 0], [5, 0]), arc([0, 0, 25], [5, 0], [-5, 0], Counterclockwise),
    ]);
    let window_rect = release(rect(-8, 3, 8, 7));
    let inputs = [&semicircle, &window_rect];
    assert!(window::prepare(inputs, &ledger(inputs), TOKEN, |_| {}).unwrap().is_some());
    let result = boolean_published_regions(&semicircle, &window_rect, Intersection, TOKEN).unwrap();
    assert_eq!(result.point_count(), 2);
    assert!(result.point(0).unwrap().0[0].radical().is_none());
    assert_same(&result, &generic(&semicircle, &window_rect));

    for fallback in [rect(-8, 5, 8, 7), rect(-8, 0, 8, 7), rect(-8, 2, 8, 4), rect(-1, 2, 8, 7)] {
        let fallback = release(fallback);
        let inputs = [&semicircle, &fallback];
        let account = ledger(inputs);
        assert!(window::prepare(inputs, &account, TOKEN, |_| {}).unwrap().is_none());
        assert_eq!((account.snapshot().used, account.snapshot().pending), (fixed(), 0));
        assert_same(&boolean_published_regions(&semicircle, &fallback, Intersection, TOKEN).unwrap(), &generic(&semicircle, &fallback));
    }

    use crate::event_merge_support::{fragments, line_points, r};
    let [x, y, u, v] = [r(-524_297, 65_537), r(2, 1), r(8, 1), r(7, 1)];
    let too_wide = fragments([
        line_points([(0, 1), (1, 1), (-2, 1)], [x, y], [u, y]),
        line_points([(1, 1), (0, 1), (-8, 1)], [u, y], [u, v]),
        line_points([(0, 1), (1, 1), (-7, 1)], [u, v], [x, v]),
        line_points([(1, 1), (0, 1), (524_297, 65_537)], [x, v], [x, y]),
    ], |fragments| publish_raw_directed_region(&[ContourInput { fragments: &fragments, closure: Closed }], TOKEN).unwrap());
    let inputs = [&semicircle, &too_wide];
    assert!(window::prepare(inputs, &ledger(inputs), TOKEN, |_| {}).unwrap().is_none());
    assert_same(&boolean_published_regions(&semicircle, &too_wide, Intersection, TOKEN).unwrap(), &generic(&semicircle, &too_wide));
}

#[test]
fn window_rejects_unreduced_frozen_rational_circle_root() {
    let source = release([
        line([0, 1, 0], [-5, 0], [5, 0]), arc([0, 0, 25], [5, 0], [-5, 0], Counterclockwise),
    ]);
    let bounds = release(rect(-8, 3, 8, 7));
    let inputs = [&source, &bounds];
    let account = ledger(inputs);
    let actual = window::prepare(inputs, &account, TOKEN, |words| {
        let first = words[0] as usize;
        assert_eq!(&words[first..first + 6], &[0, 2, 1, 1, 4, 1]);
        words[first + 4..first + 6].copy_from_slice(&[8, 2]);
    });
    assert_eq!(actual.err().expect("冻结有理根应保持互素").code, ErrorCode::CandidateRejected);
    assert_eq!((account.snapshot().used, account.snapshot().pending), (fixed(), 0));
}

#[test]
fn window_preserves_two_limb_radicand_in_manufacturing_coordinates() {
    use cosmos_intersection::PrimitiveFragment;
    let (cx, cy, radius, cut) = (100_000_000, 50_000_000, 100_000, 50_040_000);
    let lo = [cx - radius, cy];
    let hi = [cx + radius, cy];
    let squared = cosmos_numeric::create_rational_from_i128(10_000_000_000, 1).unwrap();
    let large = squared.as_ref(TOKEN).unwrap();
    let source = crate::event_merge_support::fragments([
        line([0, 1, -cy], lo, hi), arc([cx, cy, 1], hi, lo, Counterclockwise),
    ], |fragments| {
        let [bottom, PrimitiveFragment::Arc { mut circle, endpoints, direction }] = fragments else { unreachable!() };
        circle.radius_squared = &large;
        let fragments = [bottom, PrimitiveFragment::Arc { circle, endpoints, direction }];
        publish_raw_directed_region(&[ContourInput { fragments: &fragments, closure: Closed }], TOKEN).unwrap()
    });
    let (x, u, top) = (cx - 200_000, cx + 200_000, cy + 150_000);
    let bounds = crate::event_merge_support::fragments([
        line([0, 1, -cut], [x, cut], [u, cut]), line([1, 0, -u], [u, cut], [u, top]),
        line([0, 1, -top], [u, top], [x, top]), line([1, 0, -x], [x, top], [x, cut]),
    ], |fragments| publish_raw_directed_region(&[ContourInput { fragments: &fragments, closure: Closed }], TOKEN).unwrap());
    let inputs = [&source, &bounds];
    assert!(window::prepare(inputs, &ledger(inputs), TOKEN, |_| {}).unwrap().is_some());
    let clipped = boolean_published_regions(&source, &bounds, Intersection, TOKEN).unwrap();
    for i in 0..2 {
        let x = clipped.point(i).unwrap().0[0];
        let (sign, radicand) = x.radical().unwrap();
        assert_eq!(matches!(sign, Negative), i == 0);
        assert_eq!(x.center().numerator_limbs(), [100_000_000]);
        assert_eq!(radicand.numerator_limbs(), [4_105_032_704, 1]);
        assert_eq!(radicand.denominator_limbs(), [1]);
    }
    assert_same(&clipped, &generic(&source, &bounds));
}

#[test]
fn symmetric_difference_bypasses_a_qualified_intersection_window() {
    use crate::MaterialBooleanOperation::SymmetricDifference;

    let a = mixed();
    let b = release(rect(-7, 2, 32, 10));
    let inputs = [&a, &b];
    assert!(window::prepare(inputs, &ledger(inputs), TOKEN, |_| {}).unwrap().is_some());

    let ledger = ledger(inputs);
    let execute = super::super::Execution { ledger: &ledger, cancel: TOKEN, domain: LineArc };
    let request = super::super::path::Request { inputs, operation: SymmetricDifference };
    let result = request.prepare_with(&execute, true, |_, _| panic!("对称差进入求交专线"))
        .unwrap().finish(TOKEN).unwrap();
    let published = boolean_published_regions(&a, &b, SymmetricDifference, TOKEN).unwrap();
    assert_same(&result, &published);
}

#[test]
fn window_frozen_root_mutation_budget_and_final_cancellation() {
    let a = mixed();
    let b = release(rect(-7, 2, 32, 10));
    let inputs = [&a, &b];
    let corrupted = ledger(inputs);
    let request = super::super::path::Request { inputs, operation: Intersection };
    let execute = super::super::Execution { ledger: &corrupted, cancel: TOKEN, domain: LineArc };
    let error = request.prepare_with(&execute, true, |path, words| {
        assert!(matches!(path, super::super::path::Strategy::Window));
        let third = words[3] as usize;
        assert_eq!(words[third], 1);
        words[third] = 2;
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::CandidateRejected);
    assert_eq!((corrupted.snapshot().used, corrupted.snapshot().pending), (fixed(), 0));

    let success = ledger(inputs);
    let result = super::super::run_selected(inputs, Intersection, LineArc, &success, TOKEN, true, || {}).unwrap();
    let peak = success.snapshot().high_water;
    let allocation = result.borrowed_bytes().unwrap() - core::mem::size_of::<PublishedRegion>() as u64;
    assert_eq!(success.snapshot().state, LedgerState::ClosedWithResult);
    assert_eq!(success.snapshot().used, fixed() + allocation);
    assert!(peak > success.snapshot().borrowed + success.snapshot().used);
    let tight = ResourceLedger::new(borrowed_bytes(&a, &b).unwrap(), fixed(), peak - 1, peak - 1).unwrap();
    let budget = super::super::run_selected(inputs, Intersection, LineArc, &tight, TOKEN, true, || panic!("不足一字节仍到达提交"));
    assert_eq!(budget.err().unwrap().code, ErrorCode::BudgetExceeded);
    assert_eq!((tight.snapshot().state, tight.snapshot().used, tight.snapshot().pending), (LedgerState::Sealed, fixed(), 0));

    let cancelled = ledger(inputs);
    let state = CancellationState::new();
    let answer = super::super::run_selected(inputs, Intersection, LineArc, &cancelled, state.token(), true, || {
        assert_eq!((cancelled.snapshot().used, cancelled.snapshot().pending), (fixed() + allocation, 0));
        state.request_cancel();
    });
    assert_eq!(answer.err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!((cancelled.snapshot().state, cancelled.snapshot().used, cancelled.snapshot().pending), (LedgerState::Sealed, fixed(), 0));
}
