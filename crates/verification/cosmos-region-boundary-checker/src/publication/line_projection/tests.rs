use super::{LineProjectionFrame as Frame, entry::{borrowed_bytes, control, execute}, source::Source};
use crate::{PublishedRegion, region_boolean::{DirectedFragment, WORKING_SET_LIMIT, publish_integer_contours}};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_intersection::ArcDirection;
use cosmos_runtime::{LedgerState, ResourceLedger};
use cosmos_support_checker::{DirectedContour, publish_integer_support};

pub(super) const CANCEL: CancellationToken<'static> = CancellationToken::empty();
pub(super) const AXIS: Frame<'static> = Frame::from_integers([0, 0], [1, 0]);

pub(super) fn rectangle([xmin, ymin, xmax, ymax]: [i32; 4]) -> [DirectedFragment; 4] {
    let corners = [[xmin, ymin], [xmax, ymin], [xmax, ymax], [xmin, ymax]];
    std::array::from_fn(|i| DirectedFragment::Segment {
        start: corners[i],
        end: corners[(i + 1) % 4],
    })
}

pub(super) fn area(contours: &[&[DirectedFragment]]) -> PublishedRegion {
    publish_integer_contours(contours, None, CANCEL, 0).unwrap()
}

fn ledger(source: Source<'_>, frame: Frame<'_>, limit: u64) -> ResourceLedger {
    ResourceLedger::new(borrowed_bytes(source, frame, CANCEL).unwrap(), control(0).unwrap(), limit, WORKING_SET_LIMIT).unwrap()
}

pub(super) fn clean(ledger: &ResourceLedger) {
    let snapshot = ledger.snapshot();
    assert_eq!(snapshot.state, LedgerState::Sealed);
    assert_eq!(snapshot.pending, 0);
    assert_eq!(snapshot.used, snapshot.exit);
}

#[test]
fn projection_refuses_wrong_stationary_or_missing_exterior_edge() {
    let contour = [
        DirectedFragment::Arc { start: [5, 0], end: [-5, 0], center: [0, 0], direction: ArcDirection::Counterclockwise },
        DirectedFragment::Segment { start: [-5, 0], end: [5, 0] },
    ];
    let source = area(&[&contour]);
    let exterior = source.component(0).unwrap();
    let source = Source::Region(&source, &exterior);
    let tilt = Frame::from_integers([0, 0], [1, 1]);
    let attempt = ledger(source, tilt, WORKING_SET_LIMIT);
    let result = execute(source, tilt, &attempt, CANCEL, |intervals| {
        // 线段与弧的右端不同。漏掉弧内驻点就会得到同一线段投影。
        assert_eq!(intervals.len(), 2);
        intervals[1].0[1] = intervals[0].0[1];
    }, |_| {}, || panic!("错误驻点不许进入提交"));
    assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
    clean(&attempt);

    let [a, b] = [[1, 0, 3, 4], [8, 0, 10, 4]].map(rectangle);
    let source = area(&[&a, &b]);
    let exterior = source.component(0).unwrap();
    let source = Source::Region(&source, &exterior);
    let attempt = ledger(source, AXIS, WORKING_SET_LIMIT);
    let result = execute(source, AXIS, &attempt, CANCEL, |intervals| {
        let first = intervals[0];
        intervals.fill(first);
    }, |_| {}, || panic!("略过真正外片不许进入提交"));
    assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
    clean(&attempt);
}

#[test]
fn projection_rejects_frozen_gap_bridge_forged_isolated_kind_and_frame() {
    let [a, b] = [[1, 0, 3, 4], [8, 0, 10, 4]].map(rectangle);
    let region = area(&[&a, &b]);
    let exterior = region.component(0).unwrap();
    let source = Source::Region(&region, &exterior);
    let attempt = |corrupt: fn(&mut [u32])| {
        let attempt = ledger(source, AXIS, WORKING_SET_LIMIT);
        let result = execute(source, AXIS, &attempt, CANCEL, |_| {}, corrupt, || panic!("失实的冻结记录不许提交"));
        assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
        clean(&attempt);
    };
    attempt(|words| {
        let row = words[1] as usize;
        assert_eq!(words[row + 11], 3);
        words[row + 11] = 10;
    });
    attempt(|words| {
        let row = words[1] as usize;
        assert_eq!(words[row], 0);
        words[row] = 1;
    });
    attempt(|words| {
        let frame = words[0] as usize;
        assert_eq!(words[frame + 11], 1);
        words[frame + 11] = 2;
    });
}

#[test]
fn projection_refuses_unbound_comparison_cache() {
    let outline = rectangle([1, 0, 3, 4]);
    let region = area(&[&outline]);
    let exterior = region.component(0).unwrap();
    let source = Source::Region(&region, &exterior);
    let attempt = ledger(source, AXIS, WORKING_SET_LIMIT);
    let result = execute(source, AXIS, &attempt, CANCEL, |ranges| {
        let lo = &mut ranges[0].0[0].bounds;
        assert_eq!(lo[0], lo[1]);
        *lo = [lo[0] - 1; 2];
    }, |_| {}, || panic!("未经核验的比较包络不许进入提交"));
    assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
    clean(&attempt);
}

#[test]
fn projection_rejects_frozen_negative_left_loss_with_unchanged_right() {
    use cosmos_intersection::ContourClosure;
    let paths = [
        [DirectedFragment::Segment { start: [-5, 0], end: [5, 0] }],
        [DirectedFragment::Segment { start: [-2, 10], end: [5, 10] }],
    ];
    let paths = paths.each_ref().map(|fragments| DirectedContour { closure: ContourClosure::Open, fragments });
    let wire = publish_integer_support(&paths, CANCEL, 0).unwrap();
    let source = Source::Wire(&wire);
    let attempt = ledger(source, AXIS, WORKING_SET_LIMIT);
    let result = execute(source, AXIS, &attempt, CANCEL, |_| {}, |words| {
        let row = words[1] as usize;
        assert_eq!(words[row + 5], 5);
        words[row + 5] = 2;
    }, || panic!("缺失负向左端的冻结记录不许提交"));
    assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
    clean(&attempt);
}

#[test]
fn projection_keeps_charge_truth_through_budget_and_two_cancel_stages() {
    let outline = rectangle([1, 0, 3, 4]);
    let region = area(&[&outline]);
    let exterior = region.component(0).unwrap();
    let source = Source::Region(&region, &exterior);
    let full = ledger(source, AXIS, WORKING_SET_LIMIT);
    let (result, cost) = execute(source, AXIS, &full, CANCEL, |_| {}, |_| {}, || {}).unwrap();
    assert_eq!(result.interval_count(), 1);
    assert!(cost.peak_controlled_bytes > cost.borrowed_bytes + cost.result_allocation_bytes);
    assert_eq!(full.snapshot().state, LedgerState::ClosedWithResult);
    let tight = ledger(source, AXIS, cost.peak_controlled_bytes - 1);
    let error = execute(source, AXIS, &tight, CANCEL, |_| {}, |_| {}, || {}).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    clean(&tight);
    let exact = ledger(source, AXIS, cost.peak_controlled_bytes);
    assert!(execute(source, AXIS, &exact, CANCEL, |_| {}, |_| {}, || {}).is_ok());

    for stage in [ErrorStage::CandidateValidation, ErrorStage::Commit] {
        let cancel = CancellationState::new();
        let attempt = ledger(source, AXIS, WORKING_SET_LIMIT);
        let result = execute(source, AXIS, &attempt, cancel.token(), |_| {}, |_| {
            if stage == ErrorStage::CandidateValidation { cancel.request_cancel(); }
        }, || {
            if stage == ErrorStage::Commit { cancel.request_cancel(); }
        });
        let error = result.err().unwrap();
        assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(stage)));
        clean(&attempt);
    }
}
