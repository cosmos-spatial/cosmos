use super::{Difference, Intersection, TOKEN, circle, polygon, rect, release};
use super::super::{WORKING_SET_LIMIT, borrowed_bytes, contact_curves::{contact_curve_control_bytes, run_contact_curves}};
use crate::{
    PublishedContactCurve, PublishedContactCurves, PublishedRegionGeometry, RegionPoint, RegionRational,
    boolean_published_regions, contact_curves_published_regions,
    event_merge_support::{fragments, line},
};
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_intersection::{
    ArcDirection::Counterclockwise, FragmentIntersectionStorage, fragment_pair_capacity, fragment_pair_intersection,
};
use cosmos_numeric::{IntegerSign, QuadraticBranch};
use cosmos_runtime::{LedgerState, ResourceLedger};

type Scalar = ((i64, u32), Option<(i8, (i64, u32))>);
type Point = [Scalar; 2];

const fn exact(value: i64) -> Scalar { ((value, 1), None) }
const fn xy(x: i64, y: i64) -> Point { [exact(x), exact(y)] }

fn rational(value: RegionRational<'_>) -> (i64, u32) {
    let magnitude = match value.numerator_limbs() {
        [] => 0,
        &[word] => i64::from(word),
        _ => panic!("预期测试分子至多一个字"),
    };
    let numerator = match value.sign() {
        IntegerSign::Negative => -magnitude,
        IntegerSign::Positive => magnitude,
        IntegerSign::Zero => {
            assert_eq!(magnitude, 0);
            0
        }
    };
    let &[denominator] = value.denominator_limbs() else { panic!("预期一字分母") };
    (numerator, denominator)
}

fn point(point: RegionPoint<'_>) -> Point {
    point.0.map(|coordinate| {
        let radical = coordinate.radical().map(|(branch, value)| {
            let sign = match branch {
                QuadraticBranch::Negative => -1,
                QuadraticBranch::Positive => 1,
            };
            (sign, rational(value))
        });
        (rational(coordinate.center()), radical)
    })
}

fn segment(report: &PublishedContactCurves, endpoints: [Point; 2], carrier: [i64; 3]) {
    assert_eq!(report.curve_count(), 1, "应恰有一条线接触曲段");
    let curve = report.curve(0).unwrap();
    assert_eq!(curve.endpoints.map(point), endpoints);
    let PublishedRegionGeometry::Segment { a, b, c } = curve.geometry else { panic!("应为线段") };
    let terms = [a, b, c].map(rational);
    let pivot = carrier.iter().position(|&term| term != 0).unwrap();
    let (n, d) = terms[pivot];
    assert_ne!(n, 0);
    for ((actual, denominator), expected) in terms.into_iter().zip(carrier) {
        assert_eq!(actual * carrier[pivot] * i64::from(d), expected * n * i64::from(denominator));
    }
    assert!(report.curve(1).is_none());
}

fn disk_arc(curve: PublishedContactCurve<'_>) -> [Point; 2] {
    let PublishedRegionGeometry::Arc { h, k, radius_squared, direction: Counterclockwise } = curve.geometry
        else { panic!("应为逆时针圆弧") };
    assert_eq!([h, k, radius_squared].map(rational), [(0, 1), (0, 1), (4, 1)]);
    curve.endpoints.map(point)
}

#[test]
fn shared_segment_keeps_endpoint_on_the_area_boundary() {
    let a = release(rect(0, 0, 4, 2));
    let b = release(polygon([[0, -2], [4, -2], [4, 0], [2, 0], [2, 1], [0, 1]]));
    // 普通交由矩形 [0,2]×[0,1] 与水平段 [(2,0),(4,0)] 组成。
    for (left, right) in [(&a, &b), (&b, &a)] {
        let result = contact_curves_published_regions(left, right, TOKEN).unwrap();
        segment(&result, [xy(2, 0), xy(4, 0)], [0, 1, 0]);
    }
}

#[test]
fn shared_rectangle_edge_survives_disconnected_area_and_point() {
    let left = [rect(0, 0, 4, 4), rect(10, 0, 12, 2), rect(20, 0, 22, 2)];
    let right = [rect(2, 2, 6, 6), rect(12, 0, 14, 2), rect(22, 2, 24, 4)];
    let a = release(core::array::from_fn::<_, 12, _>(|i| left[i / 4][i % 4]));
    let b = release(core::array::from_fn::<_, 12, _>(|i| right[i / 4][i % 4]));
    for (first, second) in [(&a, &b), (&b, &a)] {
        segment(&contact_curves_published_regions(first, second, TOKEN).unwrap(),
            [xy(12, 0), xy(12, 2)], [1, 0, -12]);
    }
}

#[test]
fn tangent_and_identical_disks_have_no_contact_curve() {
    let disk = release(circle(0, 2, Counterclockwise));
    let equal_disk = release(circle(0, 2, Counterclockwise));
    let tangent = release(circle(4, 2, Counterclockwise));
    let empty = release([]);
    for (first, second) in [(&disk, &tangent), (&disk, &disk), (&disk, &equal_disk),
        (&empty, &disk), (&disk, &empty), (&empty, &empty)] {
        let report = contact_curves_published_regions(first, second, TOKEN).unwrap();
        assert_eq!(report.curve_count(), 0);
        assert!(report.curve(0).is_none());
        assert_eq!(report.edge_input(0, TOKEN).err().unwrap().code, ErrorCode::ResultIndexOutOfRange);
    }
}

#[test]
fn filled_circular_hole_has_both_complementary_arcs() {
    let disk = release(circle(0, 2, Counterclockwise));
    let outer = release(circle(0, 4, Counterclockwise));
    let ring = boolean_published_regions(&outer, &disk, Difference, TOKEN).unwrap();
    for (a, b) in [(&ring, &disk), (&disk, &ring)] {
        let report = contact_curves_published_regions(a, b, TOKEN).unwrap();
        assert_eq!(report.curve_count(), 2);
        let mut actual: [_; 2] = core::array::from_fn(|i| disk_arc(report.curve(i).unwrap()));
        actual.sort_unstable();
        assert_eq!(actual, [[xy(-2, 0), xy(2, 0)], [xy(2, 0), xy(-2, 0)]]);
    }
}

#[test]
fn released_contact_arc_reenters_exact_fragment_intersection() {
    let [report, swapped] = {
        let disk = release(circle(0, 2, Counterclockwise));
        let bounds = release(rect(1, -3, 3, 3));
        let cap = boolean_published_regions(&bounds, &disk, Intersection, TOKEN).unwrap();
        let rest = boolean_published_regions(&bounds, &disk, Difference, TOKEN).unwrap();
        [
            contact_curves_published_regions(&cap, &rest, TOKEN).unwrap(),
            contact_curves_published_regions(&rest, &cap, TOKEN).unwrap(),
        ]
    };
    // x=1 上的圆端点满足 y²=3，真实开弧经过右极点。极点只是计算细分点。
    let end = |sign| [exact(1), ((0, 1), Some((sign, (3, 1))))];
    for result in [report, swapped] {
        assert_eq!(result.curve_count(), 1);
        assert_eq!(disk_arc(result.curve(0).unwrap()), [end(-1), end(1)]);
        let input = result.edge_input(0, TOKEN).unwrap();
        let mut input_work = vec![0; input.reborrow_workspace_layout(TOKEN).unwrap().capacity()];
        let input = input.reborrow(&mut input_work, TOKEN).unwrap();
        let input = input.view(&mut input_work, TOKEN).unwrap();
        fragments([line([0, 1, 0], [-3, 0], [3, 0])], |[query]| {
            let arc = input.fragment();
            let plan = fragment_pair_capacity(query, arc, 4, 4).unwrap();
            let mut work = vec![0; plan.workspace_layout().capacity()];
            let mut storage = vec![0; plan.output_layout().capacity()];
            let hit = fragment_pair_intersection(query, arc, &mut work, &mut storage, &plan, TOKEN).unwrap();
            let FragmentIntersectionStorage::Points(points) = hit.into_storage()
                else { panic!("横轴与圆弧应在右极点相交") };
            assert_eq!(points.len(), 1);
            let point = points.get(0).unwrap();
            let (x, rx) = point.x().components();
            let (y, ry) = point.y().components();
            assert!(rx.is_none() && ry.is_none());
            // 互补弧命中 (−2,0)。同半径的正、负根均通过载体方程，因此必须核对符号。
            assert!(matches!(x.numerator().sign(), IntegerSign::Positive));
            assert_eq!(x.numerator().magnitude().limbs(), &[2]);
            assert_eq!(x.denominator().limbs(), &[1]);
            assert!(matches!(y.numerator().sign(), IntegerSign::Zero));
        });
    }
}

#[test]
fn rejects_a_frozen_arc_with_reversed_direction() {
    let disk = release(circle(0, 2, Counterclockwise));
    let outer = release(circle(0, 4, Counterclockwise));
    let ring = boolean_published_regions(&outer, &disk, Difference, TOKEN).unwrap();
    let ledger = curve_ledger([&disk, &ring], WORKING_SET_LIMIT);
    let corrupt = |words: &mut [u32]| {
        let first = words[0] as usize;
        assert_eq!(first, 2);
        assert_eq!(words[first], 2);
        words[first] = 1;
    };
    let result = run_contact_curves([&disk, &ring], &ledger, TOKEN, corrupt,
        || panic!("互补弧通过了冻结检查"));
    assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
    assert_sealed(&ledger);
}

fn curve_ledger([a, b]: [&crate::PublishedRegion; 2], limit: u64) -> ResourceLedger {
    ResourceLedger::new(borrowed_bytes(a, b).unwrap(), contact_curve_control_bytes().unwrap(), limit, limit).unwrap()
}

fn assert_sealed(ledger: &ResourceLedger) {
    let state = ledger.snapshot();
    assert_eq!((state.state, state.used, state.pending), (LedgerState::Sealed, state.exit, 0));
}

#[test]
fn resource_failure_and_final_cancellation_release_curve_storage() {
    let a = release(rect(0, 0, 4, 2));
    let b = release(rect(4, 0, 6, 4));
    let inputs = [&a, &b];
    let fixed = borrowed_bytes(&a, &b).unwrap() + contact_curve_control_bytes().unwrap();
    let abort = || panic!("失败调用到达提交");
    let cancelled = CancellationState::new();
    cancelled.request_cancel();
    let early = curve_ledger(inputs, fixed);
    let stopped = run_contact_curves(inputs, &early, cancelled.token(), |_| {}, abort);
    assert_eq!(stopped.err().unwrap().code, ErrorCode::Cancelled);
    assert_eq!(early.snapshot().high_water, fixed);
    assert_sealed(&early);

    let success = curve_ledger(inputs, WORKING_SET_LIMIT);
    let report = run_contact_curves(inputs, &success, TOKEN, |_| {}, || {}).unwrap();
    segment(&report, [xy(4, 0), xy(4, 2)], [1, 0, -4]);
    let state = success.snapshot();
    let committed = state.exit + report.allocation_bytes();
    assert_eq!((state.state, state.used, state.pending), (LedgerState::ClosedWithResult, committed, 0));
    assert!(state.high_water > fixed + report.allocation_bytes());
    assert_eq!(report.edge_input(usize::MAX, cancelled.token()).err().unwrap().code, ErrorCode::Cancelled);

    let limit = success.snapshot().high_water - 1;
    let tight = curve_ledger(inputs, limit);
    let limited = run_contact_curves(inputs, &tight, TOKEN, |_| {}, abort);
    assert_eq!(limited.err().unwrap().code, ErrorCode::BudgetExceeded);
    assert_sealed(&tight);
    assert!(tight.snapshot().high_water > fixed);

    let last = curve_ledger(inputs, WORKING_SET_LIMIT);
    let cancellation = CancellationState::new();
    let stopped = run_contact_curves(inputs, &last, cancellation.token(), |_| {}, || {
        let state = last.snapshot();
        assert_eq!((state.state, state.used, state.pending), (LedgerState::Open, committed, 0));
        cancellation.request_cancel();
    });
    assert_eq!(stopped.err().unwrap().code, ErrorCode::Cancelled);
    assert_sealed(&last);
}
