use super::{RegionSimilarity, SimilarityOrientation, borrowed_bytes, control, execute};
use crate::{PublishedRegion, region_boolean::{DirectedFragment, WORKING_SET_LIMIT, publish_integer_contours}};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode, ErrorStage};
use cosmos_intersection::{ArcDirection, RationalInputLimbs};
use cosmos_numeric::IntegerSign;
use cosmos_runtime::{LedgerState, ResourceLedger};

const CANCEL: CancellationToken<'static> = CancellationToken::empty();

fn circle([h, k]: [i32; 2]) -> PublishedRegion {
    let [p, q] = [[h - 2, k], [h + 2, k]];
    let arcs = [[p, q], [q, p]].map(|[start, end]| DirectedFragment::Arc {
        start, end, center: [h, k], direction: ArcDirection::Counterclockwise,
    });
    publish_integer_contours(&[&arcs], None, CANCEL, 0).unwrap()
}

fn ledger(region: &PublishedRegion, g: RegionSimilarity<'_>, limit: u64) -> ResourceLedger {
    ResourceLedger::new(borrowed_bytes(region, g).unwrap(), control(0).unwrap(), limit, WORKING_SET_LIMIT).unwrap()
}

fn clean(ledger: &ResourceLedger) {
    let snapshot = ledger.snapshot();
    assert_eq!(snapshot.state, LedgerState::Sealed);
    assert_eq!(snapshot.pending, 0);
    assert_eq!(snapshot.used, snapshot.exit);
}

#[test]
fn similarity_freeze_rejects_another_source_geometry_and_successor() {
    let original = circle([12, 7]);
    let alternate = circle([13, 7]);
    for g in [
        RegionSimilarity::translation(7, 9),
        RegionSimilarity::from_integers([1, 1], [7, 9], SimilarityOrientation::Reversing),
        RegionSimilarity::from_integers([2, 0], [0, 0], SimilarityOrientation::Preserving),
    ] {
        let reference = super::transform_published_region(&alternate, g, CANCEL, 0).unwrap().0;
        let attempt = ledger(&original, g, WORKING_SET_LIMIT);
        let result = execute(&original, g, &attempt, CANCEL, |words| {
            assert_eq!(words.len(), reference.payload().words.len());
            words.copy_from_slice(reference.payload().words);
        }, || panic!("有错的来源在冻结核对前后均不可提交"));
        assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
        clean(&attempt);

        let attempt = ledger(&original, g, WORKING_SET_LIMIT);
        let result = execute(&original, g, &attempt, CANCEL, |words| {
            let first_edge = words[original.point_count()] as usize;
            words[first_edge + 3] = 0;
        }, || panic!("后继变异须拒签"));
        assert_eq!(result.err().unwrap().code, ErrorCode::CandidateRejected);
        clean(&attempt);
    }
}

#[test]
fn similarity_uses_one_budget_and_observes_late_cancellation() {
    let source = circle([4, 7]);
    for g in [
        RegionSimilarity::translation(10, 0),
        RegionSimilarity::from_integers([1, 1], [3, 5], SimilarityOrientation::Preserving),
        RegionSimilarity::from_integers([2, 0], [0, 0], SimilarityOrientation::Preserving),
    ] {
        let normal = ledger(&source, g, WORKING_SET_LIMIT);
        let (result, cost) = execute(&source, g, &normal, CANCEL, |_| {}, || {}).unwrap();
        drop(result);
        assert!(cost.peak_controlled_bytes > cost.borrowed_bytes + cost.result_allocation_bytes);

        let denied = ledger(&source, g, cost.peak_controlled_bytes - 1);
        let error = execute(&source, g, &denied, CANCEL, |_| {}, || {}).err().unwrap();
        assert_eq!(error.code, ErrorCode::BudgetExceeded);
        clean(&denied);

        let exact = ledger(&source, g, cost.peak_controlled_bytes);
        let result = execute(&source, g, &exact, CANCEL, |_| {}, || {}).unwrap();
        assert_eq!(result.1, cost);
        drop(result);

        let cancel = CancellationState::new();
        let late = ledger(&source, g, WORKING_SET_LIMIT);
        let error = execute(&source, g, &late, cancel.token(), |_| {}, || {
            cancel.request_cancel();
        }).err().unwrap();
        assert_eq!(error.code, ErrorCode::Cancelled);
        assert_eq!(error.stage, Some(ErrorStage::Commit));
        clean(&late);
    }
}

#[test]
fn similarity_uniform_scale_rejects_unreduced_and_noncanonical_zero() {
    let half = RationalInputLimbs { sign: IntegerSign::Positive, numerator: &[1], denominator: &[2] };
    let zero = RationalInputLimbs { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] };
    let half = RegionSimilarity::from_limbs([half, zero], [zero; 2], SimilarityOrientation::Preserving);
    let twice = RegionSimilarity::from_integers([2, 0], [0, 0], SimilarityOrientation::Preserving);
    for (center, zero_axis) in [([3, 7], false), ([2, 7], true)] {
        let source = super::transform_published_region(&circle(center), half, CANCEL, 0).unwrap().0;
        let attempt = ledger(&source, twice, WORKING_SET_LIMIT);
        let error = execute(&source, twice, &attempt, CANCEL, |words| {
            let x = words[0] as usize;
            if zero_axis {
                assert_eq!(&words[x..x + 5], &[0, 0, 0, 1, 1]);
                words[x + 4] = 2;
            } else {
                assert_eq!(&words[x..x + 6], &[0, 1, 1, 1, 1, 1]);
                words[x + 4..x + 6].copy_from_slice(&[2, 2]);
            }
        }, || panic!("数值相等的非规范坐标须拒签")).err().unwrap();
        assert_eq!(error.code, ErrorCode::CandidateRejected);
        clean(&attempt);
    }
}

#[test]
fn similarity_uniform_scale_rejects_a_wrong_wide_field() {
    let large = RationalInputLimbs { sign: IntegerSign::Positive, numerator: &[0, 0, 1], denominator: &[1] };
    let zero = RationalInputLimbs { sign: IntegerSign::Zero, numerator: &[], denominator: &[1] };
    let large = RegionSimilarity::from_limbs([large, zero], [zero; 2], SimilarityOrientation::Preserving);
    let twice = RegionSimilarity::from_integers([2, 0], [0, 0], SimilarityOrientation::Preserving);
    let source = super::transform_published_region(&circle([0, 0]), large, CANCEL, 0).unwrap().0;
    let (expected, cost) = super::transform_published_region(&source, twice, CANCEL, 0).unwrap();
    let attempt = ledger(&source, twice, WORKING_SET_LIMIT);
    let error = execute(&source, twice, &attempt, CANCEL, |words| {
        let first_edge = words[source.point_count()] as usize;
        // 两个 0/1 圆心分量各有四字。变异保留 5 字规范分子及单位分母。
        let radius = first_edge + 7 + 2 * 4;
        assert_eq!(&words[radius..radius + 9], &[1, 5, 1, 0, 0, 0, 0, 16, 1]);
        words[radius + 3] = 1;
    }, || panic!("错误宽字段的逆商须拒签")).err().unwrap();
    assert_eq!(error.code, ErrorCode::CandidateRejected);
    clean(&attempt);
    drop(expected);

    let denied = ledger(&source, twice, cost.peak_controlled_bytes - 1);
    let error = execute(&source, twice, &denied, CANCEL, |_| {}, || {}).err().unwrap();
    assert_eq!(error.code, ErrorCode::BudgetExceeded);
    clean(&denied);
}

#[test]
fn similarity_shared_parameter_magnitudes_participate_in_admission() {
    let source = circle([0, 0]);
    let words = [1, 0, 0, 0, 3];
    let one = RationalInputLimbs { sign: IntegerSign::Positive, numerator: &[1], denominator: &words };
    let fake = RationalInputLimbs { sign: IntegerSign::Positive, numerator: &[3], denominator: &words };
    let g = RegionSimilarity::from_limbs([one, fake], [one, fake], SimilarityOrientation::Preserving);
    assert_eq!(borrowed_bytes(&source, g).unwrap(), source.borrowed_bytes().unwrap()
        + std::mem::size_of::<CancellationState>() as u64 + 28);

    let state = CancellationState::new();
    state.request_cancel();
    let error = super::transform_published_region(&source, g, state.token(), 0).err().unwrap();
    assert_eq!(error.stage, Some(ErrorStage::InputValidation));
    assert_eq!(error.code, ErrorCode::Cancelled);
}
