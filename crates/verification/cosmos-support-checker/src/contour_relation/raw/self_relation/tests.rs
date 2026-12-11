use super::{WORKING_SET_LIMIT, control, input, recognize_checked, run};
use crate::{
    ContourRelationKind::{Contact, Crossing, Overlap},
    ContourSelfRelationConclusionKind::{HasSelfRelation, NoSelfRelation},
    OriginalFragmentPosition, recognize_raw_contour_relation, recognize_raw_self_relation,
};
use crate::event_merge_support::{arc, fragments, line};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::{ArcDirection::Counterclockwise, ContourClosure::{Closed, Open}, ContourInput};
use cosmos_runtime::{LedgerState, ResourceLedger};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn position(source: OriginalFragmentPosition) -> (u64, u64) {
    (source.contour(), source.fragment())
}

#[test]
fn self_relation_ignores_cross_contour_contact_and_aliased_overlap() {
    let empty = recognize_raw_self_relation(&[], TOKEN).unwrap();
    assert_eq!(empty.kind(), NoSelfRelation);
    assert_eq!(empty.report(), None);
    fragments([
        line([0, 1, 0], [0, 0], [4, 0]),
        line([1, 0, -2], [2, 0], [2, 4]),
    ], |row| {
        let [horizontal, vertical] = [&row[..1], &row[1..]]
            .map(|fragments| ContourInput { fragments, closure: Open });
        let alias = ContourInput { fragments: horizontal.fragments, closure: Open };
        let contours = [horizontal, vertical, alias];
        let batch = |contours| recognize_raw_contour_relation(contours, TOKEN).unwrap().report().unwrap().kind();
        assert_eq!(batch(&contours[..2]), Contact);
        let contact = recognize_raw_self_relation(&contours[..2], TOKEN).unwrap();
        assert_eq!(contact.kind(), NoSelfRelation);
        assert_eq!(contact.report(), None);
        assert_eq!(batch(&contours[..]), Overlap);
        assert_eq!(recognize_raw_self_relation(&contours, TOKEN).unwrap().report(), None);
    });
}

#[test]
fn self_relation_reports_exact_line_arc_contact_inside_one_contour() {
    fragments([
        line([0, 1, -6], [6, 6], [7, 6]),
        line([0, 1, 0], [4, 0], [-4, 0]),
        line([1, 0, 4], [-4, 0], [-4, 1]),
        line([0, 1, -1], [-4, 1], [-1, 1]),
        arc([0, 1, 1], [-1, 1], [1, 1], Counterclockwise),
    ], |row| {
        let contours = [
            ContourInput { fragments: &row[..1], closure: Open },
            ContourInput { fragments: &row[1..], closure: Open },
        ];
        let conclusion = recognize_raw_self_relation(&contours, TOKEN).unwrap();
        assert_eq!(conclusion.kind(), HasSelfRelation);
        let report = conclusion.report().unwrap();
        assert_eq!(report.kind(), Contact);
        // 圆弧与首片段只在 (0,0) 相切，切点位于两条原始片段的内部。
        let mut actual = report.passages().unwrap().map(|passage| position(passage.fragment().unwrap()));
        actual.sort_unstable();
        assert_eq!(actual, [(1, 0), (1, 3)]);
    });
}

#[test]
fn self_relation_finds_split_crossing_despite_earlier_cross_contour_overlap() {
    let report = fragments([
        line([0, 1, -6], [6, 6], [7, 6]),
        line([1, -1, 0], [0, 0], [2, 2]),
        line([1, -1, 0], [2, 2], [4, 4]),
        line([0, 1, -4], [4, 4], [0, 4]),
        line([1, 1, -4], [0, 4], [4, 0]),
        line([0, 1, 0], [4, 0], [0, 0]),
    ], |row| {
        let contours = [
            ContourInput { fragments: &row[..1], closure: Open },
            ContourInput { fragments: &row[..1], closure: Open },
            ContourInput { fragments: &row[1..], closure: Closed },
        ];
        let whole = recognize_raw_contour_relation(&contours, TOKEN).unwrap().report().unwrap();
        assert_eq!(whole.kind(), Overlap);
        recognize_raw_self_relation(&contours, TOKEN).unwrap().report().unwrap()
    });
    assert_eq!(report.kind(), Crossing);
    let passages = report.passages().unwrap();
    let join = passages.iter().find_map(|passage| passage.join()).unwrap();
    assert_eq!(join.map(position), [(2, 0), (2, 1)]);
    let interior = passages.iter().find_map(|passage| passage.fragment()).unwrap();
    assert_eq!(position(interior), (2, 3));
}

#[test]
fn self_relation_locates_both_overlap_sources_and_checks_every_later_contour() {
    fragments([
        line([0, 1, -6], [6, 6], [7, 6]),
        line([1, 0, -7], [7, 6], [7, 8]),
        line([0, 1, 0], [0, 0], [4, 0]),
        line([0, 1, 0], [4, 0], [0, 0]),
        line([0, 1, 0], [8, 0], [8, 0]),
        line([0, 1, -1], [8, 0], [9, 0]),
    ], |row| {
        let bent = || ContourInput { fragments: &row[..2], closure: Open };
        let reverse = || ContourInput { fragments: &row[2..4], closure: Closed };
        assert_eq!(recognize_raw_self_relation(&[bent()], TOKEN).unwrap().report(), None);
        let conclusion = recognize_raw_self_relation(&[bent(), reverse(), bent()], TOKEN).unwrap();
        let report = conclusion.report().unwrap();
        assert_eq!(report.kind(), Overlap);
        let mut actual = report.overlap().unwrap().map(position);
        actual.sort_unstable();
        assert_eq!(actual, [(1, 0), (1, 1)]);

        let disconnected = [row[0], row[2]];
        let invalid = [
            (&row[..0], Open, ErrorCode::ContractMismatch),
            (&disconnected[..], Open, ErrorCode::ContractMismatch),
            (&row[..2], Closed, ErrorCode::ContractMismatch),
            (&row[4..5], Open, ErrorCode::InternalInvariantViolation),
            (&row[5..6], Open, ErrorCode::InternalInvariantViolation),
        ];
        for (fragments, closure, code) in invalid {
            let contours = [bent(), reverse(), ContourInput { fragments, closure }];
            assert_eq!(recognize_raw_self_relation(&contours, TOKEN).unwrap_err().code, code);
        }
    });
}

#[test]
fn self_relation_seals_shared_budget_and_cancels_before_returning_a_witness() {
    fragments([
        line([0, 1, 0], [0, 0], [4, 0]),
        line([0, 1, 0], [4, 0], [0, 0]),
    ], |row| {
        let dense = core::array::from_fn::<_, 32, _>(|index| row[index % 2]);
        let contours = [
            ContourInput { fragments: &row, closure: Closed },
            ContourInput { fragments: &dense, closure: Closed },
        ];
        let borrowed = input::measure(
            &contours, WORKING_SET_LIMIT, control::self_relation_preparation_bytes().unwrap(), TOKEN,
        ).unwrap().borrowed_bytes;
        let fixed = control::self_relation_geometry_bytes().unwrap();
        let ledger = |limit| ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
        let check_clean = |ledger: &ResourceLedger| {
            let state = ledger.snapshot();
            assert_eq!(state.state, LedgerState::Sealed);
            assert_eq!(state.used, state.exit);
            assert_eq!(state.pending, 0);
        };
        let full = ledger(WORKING_SET_LIMIT);
        let witness = run(&contours, &full, TOKEN, || check_clean(&full)).unwrap();
        assert_eq!(witness.report().unwrap().kind(), Overlap);
        let peak = full.snapshot().high_water;
        let exact = ledger(peak);
        assert_eq!(run(&contours, &exact, TOKEN, || check_clean(&exact)).unwrap(), witness);

        // 若见证之后仍对后续轮廓建立完整事件，同一预算不足以保留全部盒候选。
        let unused_events = ledger(peak);
        let last = &contours[1..];
        let bits = input::contour_bits(&last[0], TOKEN).unwrap();
        let error = recognize_checked(last, dense.len(), bits, super::RelationScope::EntireBatch, &unused_events, TOKEN).unwrap_err();
        assert_eq!(error.code, ErrorCode::BudgetExceeded);
        unused_events.seal().unwrap();
        check_clean(&unused_events);

        let short = ledger(peak - 1);
        let error = run(&contours, &short, TOKEN, || panic!("短预算不得提交")).unwrap_err();
        assert_eq!(error.code, ErrorCode::BudgetExceeded);
        check_clean(&short);

        let cancel = CancellationState::new();
        let cancelled = ledger(peak);
        let error = run(&contours, &cancelled, cancel.token(), || {
            check_clean(&cancelled);
            cancel.request_cancel();
        }).unwrap_err();
        assert_eq!(error.code, ErrorCode::Cancelled);
        assert_eq!(recognize_raw_self_relation(&contours, cancel.token()).unwrap_err().code,
            ErrorCode::Cancelled);
    });
}
