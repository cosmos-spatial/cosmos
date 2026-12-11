use super::*;
use crate::{DirectedFragment, RegionSimilarity, SimilarityOrientation, publish_integer_contours, transform_published_region};
use cosmos_foundation::CancellationState;
use cosmos_intersection::{ArcDirection, FillRule, RationalInputLimbs};
use cosmos_numeric::IntegerSign::{Positive, Zero};
use cosmos_pointset_checker::RawPoint32;
use cosmos_runtime::LedgerState;

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn point(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, y)).unwrap() }

fn rectangle() -> PublishedRegion {
    let corners = [[0, 0], [4, 0], [4, 4], [0, 4]];
    let edges = core::array::from_fn::<_, 4, _>(|i| DirectedFragment::Segment {
        start: corners[i], end: corners[(i + 1) % corners.len()],
    });
    publish_integer_contours(&[&edges], Some(FillRule::EvenOdd), TOKEN, 0).unwrap()
}

fn circle(center: [i32; 2], [first, second]: [[i32; 2]; 2]) -> [DirectedFragment; 2] {
    [[first, second], [second, first]].map(|[start, end]| DirectedFragment::Arc {
        start, end, center, direction: ArcDirection::Counterclockwise,
    })
}

fn scaled(source: &PublishedRegion, numerator: &[u32], denominator: &[u32], translation: [RationalInputLimbs<'_>; 2])
    -> PublishedRegion
{
    let scale = RationalInputLimbs { sign: Positive, numerator, denominator };
    let transform = RegionSimilarity::from_limbs([scale, ZERO], translation, SimilarityOrientation::Preserving);
    transform_published_region(source, transform, TOKEN, 0).unwrap().0
}

const ZERO: RationalInputLimbs<'static> = RationalInputLimbs { sign: Zero, numerator: &[], denominator: &[1] };

#[test]
fn region_location_fractional_circle_uses_boxes_and_exact_budget() {
    use RegionPointLocation::{Boundary, Exterior, Interior};
    let edges = circle([-3, 4], [[-8, 4], [2, 4]]);
    let source = publish_integer_contours(&[&edges], Some(FillRule::EvenOdd), TOKEN, 0).unwrap();
    let region = scaled(&source, &[3], &[10], [ZERO; 2]);
    // 圆心 (-9/10,6/5)、半径 3/2，既有非整弧端也有真整点边界。
    let input = [point(0, 0), point(-1, 1), point(0, -1), point(0, 0)];
    let expected = [Boundary, Interior, Exterior, Boundary];
    let ledger = admission(&region, size_of_val(&input), 0, true, WORKING_SET_LIMIT, TOKEN).unwrap();
    let mut scratch = [Exterior as u8; 4];
    let remaining = circle_boxes::locate(&region, &input, &mut scratch, &ledger, TOKEN).unwrap()
        .expect("分数整圆应进入闭盒树");
    assert!(remaining.as_slice().is_empty());
    assert_eq!(scratch, expected.map(|p| p as u8));
    drop(remaining);
    let answer = run(&region, &input, &ledger, TOKEN, || {}).unwrap();
    assert!(answer.iter().eq(expected));

    let peak = answer.cost().peak_controlled_bytes;
    let exact = admission(&region, size_of_val(&input), 0, true, peak, TOKEN).unwrap();
    assert!(run(&region, &input, &exact, TOKEN, || {}).unwrap().iter().eq(expected));
    let tight = admission(&region, size_of_val(&input), 0, true, peak - 1, TOKEN).unwrap();
    let err = run(&region, &input, &tight, TOKEN, || panic!("超限结果不得提交")).err().unwrap();
    assert_eq!(err.code, cosmos_foundation::ErrorCode::BudgetExceeded);
    assert_closed(&tight);
    let ledger = admission(&region, size_of_val(&input), 0, true, peak, TOKEN).unwrap();
    let state = CancellationState::new();
    let err = run(&region, &input, &ledger, state.token(), || state.request_cancel()).err().unwrap();
    assert_eq!((err.code, err.stage), (cosmos_foundation::ErrorCode::Cancelled, Some(ErrorStage::Commit)));
    assert_closed(&ledger);
}

#[test]
fn region_location_fractional_circle_and_irrational_remainder() {
    use RegionPointLocation::{Boundary, Exterior, Interior};
    let exact = circle([-3, 4], [[-8, 4], [2, 4]]);
    let irrational = circle([42, 40], [[44, 42], [40, 38]]);
    let source = publish_integer_contours(&[&exact, &irrational], Some(FillRule::EvenOdd), TOKEN, 0).unwrap();
    let region = scaled(&source, &[1], &[2], [ZERO; 2]);
    let input = [point(1, 2), point(22, 21), point(21, 20), point(22, 22), point(0, 2)];
    let expected = [Boundary, Boundary, Interior, Exterior, Interior];
    let ledger = admission(&region, size_of_val(&input), 0, true, WORKING_SET_LIMIT, TOKEN).unwrap();
    let mut scratch = [Exterior as u8; 5];
    let remaining = circle_boxes::locate(&region, &input, &mut scratch, &ledger, TOKEN).unwrap().unwrap();
    assert_eq!(remaining.as_slice().len(), 2);
    assert_eq!(scratch, [Boundary, Exterior, Exterior, Exterior, Interior].map(|p| p as u8));
    drop(remaining);
    assert!(run(&region, &input, &ledger, TOKEN, || {}).unwrap().iter().eq(expected));

    // 依次覆盖轴域乘积超限、三个字的圆心分母、五个字的平方半径分母。
    let source = publish_integer_contours(&[&exact], Some(FillRule::EvenOdd), TOKEN, 0).unwrap();
    let unit = circle([0, 0], [[-1, 0], [1, 0]]);
    let unit = publish_integer_contours(&[&unit], Some(FillRule::EvenOdd), TOKEN, 0).unwrap();
    let limited = [10_000_000_000u64 as u32, (10_000_000_000u64 >> 32) as u32];
    let wide = [1, 0, 1];
    let input = [point(0, 0), point(1, 0)];
    for (source, denominator, origin) in [(&source, &limited[..], Boundary), (&source, &wide[..], Boundary),
        (&unit, &wide[..], Interior)]
    {
        let region = scaled(source, &[1], denominator, [ZERO; 2]);
        let ledger = admission(&region, size_of_val(&input), 0, true, WORKING_SET_LIMIT, TOKEN).unwrap();
        let mut scratch = [Boundary as u8; 2];
        assert!(circle_boxes::locate(&region, &input, &mut scratch, &ledger, TOKEN).unwrap().is_none());
        assert_eq!(scratch, [Boundary as u8; 2]);
        assert!(run(&region, &input, &ledger, TOKEN, || {}).unwrap().iter().eq([origin, Exterior]));
    }
}

#[test]
fn region_location_allocation_budget_and_commit_cancellation() {
    let region = rectangle();
    let input = [point(2, 2), point(0, 2), point(-1, 3), point(2, 2)];
    let ledger = admission(&region, size_of_val(&input), 0, true, WORKING_SET_LIMIT, TOKEN).unwrap();
    let answer = run(&region, &input, &ledger, TOKEN, || {}).unwrap();
    assert_eq!(answer.cost().borrowed_bytes,
        region.borrowed_bytes().unwrap() + size_of_val(&input) as u64 + size_of::<CancellationState>() as u64);
    assert!(answer.iter().eq([RegionPointLocation::Interior, RegionPointLocation::Boundary,
        RegionPointLocation::Exterior, RegionPointLocation::Interior]));
    let actual = answer.cost().peak_controlled_bytes;
    assert_eq!(ledger.snapshot().state, LedgerState::ClosedWithResult);

    let tight = admission(&region, size_of_val(&input), 0, true, actual - 1, TOKEN).unwrap();
    let error = run(&region, &input, &tight, TOKEN, || panic!("预算拒绝不得到达提交")).err().unwrap();
    assert_eq!(error.code, cosmos_foundation::ErrorCode::BudgetExceeded);
    assert_closed(&tight);
    let exact = admission(&region, size_of_val(&input), 0, true, actual, TOKEN).unwrap();
    assert!(run(&region, &input, &exact, TOKEN, || {}).unwrap().iter().eq(answer.iter()));

    let state = CancellationState::new();
    let ledger = admission(&region, size_of_val(&input), 0, true, WORKING_SET_LIMIT, TOKEN).unwrap();
    let error = run(&region, &input, &ledger, state.token(), || {
        let now = ledger.snapshot();
        assert_eq!(now.pending, 0);
        assert_eq!(now.used - now.exit, answer.cost().result_allocation_bytes);
        state.request_cancel();
    }).err().unwrap();
    assert_eq!((error.code, error.stage, error.input_index),
        (cosmos_foundation::ErrorCode::Cancelled, Some(ErrorStage::Commit), None));
    assert_closed(&ledger);
}

#[test]
fn region_location_saturated_circle_boxes_rewrites_partial_results() {
    let rings: Vec<_> = (1..=64i32).map(|r| circle([0, 0], [[-r, 0], [r, 0]])).collect();
    let rings: Vec<_> = rings.iter().map(|r| r.as_slice()).collect();
    let region = publish_integer_contours(&rings, Some(FillRule::EvenOdd), TOKEN, 0).unwrap();
    let fractional = scaled(&region, &[1], &[3], [ZERO; 2]);
    for (region, y) in [(&region, 64), (&fractional, 21)] {
        assert!(native::can_try(region));
        let mut input = [point(0, 0); 300];
        input[0] = point(0, y);
        let ledger = admission(region, size_of_val(&input), 0, true, WORKING_SET_LIMIT, TOKEN).unwrap();
        let mut candidate = [RegionPointLocation::Interior as u8; 300];
        assert!(circle_boxes::locate(region, &input, &mut candidate, &ledger, TOKEN).unwrap().is_none());
        assert_eq!(candidate[0], RegionPointLocation::Boundary as u8);
        assert_eq!(candidate[299], RegionPointLocation::Interior as u8);
        assert_eq!(ledger.snapshot().pending, 0);
        assert_eq!(ledger.snapshot().used, ledger.snapshot().exit);
        let final_result = run(region, &input, &ledger, TOKEN, || {}).unwrap();
        assert_eq!(final_result.get(0), Some(RegionPointLocation::Boundary));
        assert!(final_result.iter().skip(1).all(|r| r == RegionPointLocation::Exterior));
    }
}

#[test]
fn region_location_circle_box_and_remaining_walks_share_closed_boundary() {
    let round = [[[-10, 0], [10, 0]], [[10, 0], [-10, 0]]].map(|[start, end]| DirectedFragment::Arc {
        start, end, center: [0, 0], direction: cosmos_intersection::ArcDirection::Counterclockwise,
    });
    let cap = |first: i32, end: i32| [DirectedFragment::Arc { start: [first, 0], end: [end, 0],
        center: [(first + end) / 2, 0], direction: cosmos_intersection::ArcDirection::Clockwise },
        DirectedFragment::Segment { start: [end, 0], end: [first, 0] }];
    use RegionPointLocation::{Interior, Boundary, Exterior};
    let tangent = cap(10, 14);
    let hole = cap(-2, 2);
    for (part, input, parts, result) in [
        (&tangent, [point(10, 0), point(12, 0), point(0, 10), point(11, 1), point(10, 1)],
         [Boundary, Exterior, Boundary, Exterior, Exterior], [Boundary, Boundary, Boundary, Interior, Exterior]),
        (&hole, [point(0, 1), point(0, 0), point(10, 0), point(5, 1), point(20, 0)],
         [Interior, Interior, Boundary, Interior, Exterior], [Exterior, Boundary, Boundary, Interior, Exterior]),
    ] {
        let region = publish_integer_contours(&[&round, part], Some(FillRule::EvenOdd), TOKEN, 0).unwrap();
        assert!(native::can_try(&region));
        let ledger = admission(&region, size_of_val(&input), 0, true, WORKING_SET_LIMIT, TOKEN).unwrap();
        let mut scratch = [Exterior as u8; 5];
        let remaining = circle_boxes::locate(&region, &input, &mut scratch, &ledger, TOKEN).unwrap().unwrap();
        assert_eq!(remaining.as_slice().len(), 2);
        assert_eq!(scratch, parts.map(|p| p as u8));
        drop(remaining);
        let located = run(&region, &input, &ledger, TOKEN, || {}).unwrap();
        assert!(located.iter().eq(result));
    }

    let region = publish_integer_contours(&[&round, &tangent, &hole], Some(FillRule::EvenOdd), TOKEN, 0).unwrap();
    let input = [point(0, 1), point(10, 0), point(11, 1), point(0, 0), point(20, 0)];
    let ledger = admission(&region, size_of_val(&input), 0, true, WORKING_SET_LIMIT, TOKEN).unwrap();
    let mut scratch = [Interior as u8; 5];
    assert!(native::can_try(&region));
    assert!(circle_boxes::locate(&region, &input, &mut scratch, &ledger, TOKEN).unwrap().is_none());
    assert_eq!(scratch, [Interior as u8; 5]);
    let located = run(&region, &input, &ledger, TOKEN, || {}).unwrap();
    assert!(located.iter().eq([Exterior, Boundary, Interior, Boundary, Exterior]));
}

fn assert_closed(ledger: &ResourceLedger) {
    let state = ledger.snapshot();
    assert_eq!(state.state, LedgerState::Sealed);
    assert_eq!(state.pending, 0);
    assert_eq!(state.used, state.exit);
}
