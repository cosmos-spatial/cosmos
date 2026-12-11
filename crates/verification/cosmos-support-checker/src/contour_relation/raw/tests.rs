use super::{RawContourBatch, control, input, recognize_raw_contour_relation, run, WORKING_SET_LIMIT};
use crate::{ContourRelationConclusionKind::NoRelation, ContourRelationKind, OriginalFragmentPosition};
use crate::event_merge_support::{arc, each_open, fragments, line};
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_intersection::{
    ArcDirection::Counterclockwise, ContourClosure::{Closed, Open}, ContourInput,
    PointInput, PrimitiveFragment, RationalInputLimbs, RationalLineInput, check_rational_input,
};
use cosmos_memory::typed_scratch_allocation_bytes;
use cosmos_numeric::{IntegerSign, NaturalCapacity, QuadraticRef, RationalRef};
use cosmos_runtime::{LedgerState, ResourceLedger};
use core::mem::{size_of, size_of_val};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

fn position(source: OriginalFragmentPosition) -> (u64, u64) {
    (source.contour(), source.fragment())
}

#[test]
fn raw_mixed_contact_uses_actual_large_component_width() {
    fragments([
        line([0, 65_537, 0], [65_535, 0], [65_539, 0]),
        arc([65_537, 1, 1], [65_536, 1], [65_538, 1], Counterclockwise),
    ], |sources| {
        // 唯一交点 (65537, 0) 同时位于两条原出现的内部，圆弧在横线上方。
        let report = recognize_raw_contour_relation(&each_open(&sources), TOKEN).unwrap().report().unwrap();
        assert_eq!(report.kind(), ContourRelationKind::Contact);
        let mut actual = report.passages().unwrap().map(|p| position(p.fragment().unwrap()));
        actual.sort_unstable();
        assert_eq!(actual, [(0, 0), (1, 0)]);
    });
}

#[test]
fn raw_empty_and_negative_are_distinct_from_a_late_invalid_contour() {
    assert_eq!(recognize_raw_contour_relation(&[], TOKEN).unwrap().kind(), NoRelation);
    fragments([
        line([0, 1, 0], [0, 0], [4, 0]),
        line([1, 0, -2], [2, -3], [2, 3]),
        line([0, 1, -6], [0, 6], [4, 6]),
        line([1, 0, -4], [4, 0], [4, 4]),
    ], |sources| {
        let bent = [sources[0], sources[3]];
        let no_relation = [
            ContourInput { fragments: &bent, closure: Open },
            ContourInput { fragments: &sources[2..3], closure: Open },
        ];
        assert_eq!(recognize_raw_contour_relation(&no_relation, TOKEN).unwrap().kind(), NoRelation);

        let prefix = &each_open(&sources)[..2];
        assert_eq!(recognize_raw_contour_relation(prefix, TOKEN).unwrap().report().unwrap().kind(),
            ContourRelationKind::Crossing);
        for (row, closure) in [(&sources[2..2], Open), (&sources[2..], Open), (&sources[3..], Closed)] {
            let invalid = [
                ContourInput { fragments: prefix[0].fragments, closure: Open },
                ContourInput { fragments: prefix[1].fragments, closure: Open },
                ContourInput { fragments: row, closure },
            ];
            let error = recognize_raw_contour_relation(&invalid, TOKEN).unwrap_err();
            assert_eq!(error.code, ErrorCode::ContractMismatch);
        }
    });
}

#[test]
fn preparation_stops_when_a_prefix_already_exceeds_budget() {
    fragments([line([0, 1, 0], [0, 0], [4, 0])], |row| {
        let contours = [
            ContourInput { fragments: &row, closure: Open },
            ContourInput { fragments: &[], closure: Open },
        ];
        let fixed = control::preparation_bytes().unwrap();
        let prefix = fixed + size_of_val(&contours) as u64 + size_of_val(&row) as u64
            + typed_scratch_allocation_bytes::<[usize; 2]>(2).unwrap();
        // 目录与第一条轮廓的片段切片就足以超额，不能由第二条的空切片掩盖。
        for limit in [prefix - 1, fixed - 1] {
            assert_eq!(input::measure(&contours, limit, 0, TOKEN).err().unwrap().code,
                ErrorCode::BudgetExceeded);
        }
        assert_eq!(input::measure(&contours, WORKING_SET_LIMIT, 0, TOKEN).err().unwrap().code,
            ErrorCode::ContractMismatch);

        // 调用方保留的固定控制也在登记前缀时扣除，不能推迟到几何阶段。
        let caller_control = 4096;
        let limit = prefix + caller_control - 1;
        assert_eq!(RawContourBatch::measure(&contours, limit, 0, TOKEN).err().unwrap().code,
            ErrorCode::ContractMismatch);
        assert_eq!(RawContourBatch::measure(&contours, limit, caller_control, TOKEN).err().unwrap().code,
            ErrorCode::BudgetExceeded);

        let cancel = CancellationState::new();
        cancel.request_cancel();
        assert_eq!(input::measure(&contours, fixed - 1, 0, cancel.token()).err().unwrap().code,
            ErrorCode::Cancelled);
    });
}

#[test]
fn aliased_input_charges_each_live_byte_once() {
    let words = [1u32, 2, 3];
    let one = [1u32];
    let capacity = NaturalCapacity::for_max_bits(64).unwrap();
    let scratch = NaturalCapacity::for_max_bits(65).unwrap();
    let mut workspace = [0; 12];
    let mut rational = |numerator| check_rational_input(RationalInputLimbs {
        sign: IntegerSign::Positive, numerator, denominator: &one,
    }, &mut workspace, &capacity, &scratch, TOKEN).unwrap();
    let a = rational(&words[..2]);
    let b = rational(&words[1..]);
    let x = QuadraticRef::rational(&a);
    let y = QuadraticRef::rational(&b);
    let row = [PrimitiveFragment::Segment {
        line: RationalLineInput { a: &a, b: &b, c: &a },
        endpoints: [PointInput { x: &x, y: &y }, PointInput { x: &y, y: &x }],
    }];
    let contours = [
        ContourInput { fragments: &row, closure: Open },
        ContourInput { fragments: &row, closure: Open },
    ];
    // 计量本身只访问只读描述。几何资格仍由候选阶段核对。
    let plan = input::measure(&contours, WORKING_SET_LIMIT, 0, TOKEN).unwrap();
    let expected = size_of_val(&contours) + size_of_val(&row)
        + 2 * size_of::<QuadraticRef<'_, '_, '_>>() + 2 * size_of::<RationalRef<'_, '_>>()
        + size_of_val(&words) + size_of_val(&one);
    assert_eq!(plan.borrowed_bytes, expected as u64);
    assert_eq!(plan.fragments, 2);
    assert_eq!(plan.component_bits, [34, 34]);
    assert_eq!(input::measure(&contours, expected as u64, 0, TOKEN).err().unwrap().code,
        ErrorCode::BudgetExceeded);

    fragments([line([0, 1, 0], [0, 0], [4, 0])], |row| {
        let contours = core::array::from_fn::<_, 2, _>(|_| ContourInput { fragments: &row, closure: Open });
        // 描述及幅值共享不合并轮廓中的原始出现，开区间 (0,4) 的来源仍有两个。
        let report = recognize_raw_contour_relation(&contours, TOKEN).unwrap().report().unwrap();
        assert_eq!(report.kind(), ContourRelationKind::Overlap);
        let mut positions = report.overlap().unwrap().map(position);
        positions.sort_unstable();
        assert_eq!(positions, [(0, 0), (1, 0)]);
    });
}

#[test]
fn raw_budget_and_final_cancellation_release_all_temporary_storage() {
    fragments([
        line([0, 1, 0], [-4, 0], [4, 0]),
        line([1, 0, 0], [0, -3], [0, 3]),
    ], |sources| {
        let contours = each_open(&sources);
        let plan = input::measure(&contours, WORKING_SET_LIMIT, 0, TOKEN).unwrap();
        let fixed_control = control::geometry_bytes().unwrap();
        let ledger = ResourceLedger::new(plan.borrowed_bytes, fixed_control,
            WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        let check_clean = |ledger: &ResourceLedger| {
            let state = ledger.snapshot();
            assert_eq!(state.state, LedgerState::Sealed);
            assert_eq!(state.used, state.exit);
            assert_eq!(state.pending, 0);
        };
        let success = run(&contours, &plan, &ledger, TOKEN, || check_clean(&ledger)).unwrap();
        let limit = ledger.snapshot().high_water - 1;
        let short = ResourceLedger::new(plan.borrowed_bytes, fixed_control, limit, limit).unwrap();
        let failure = run(&contours, &plan, &short, TOKEN, || panic!("短预算不得提交"));
        assert_eq!(failure.unwrap_err().code, ErrorCode::BudgetExceeded);
        assert!(short.snapshot().high_water > plan.borrowed_bytes + fixed_control);
        check_clean(&short);

        let cancel = CancellationState::new();
        let cancelled = ResourceLedger::new(plan.borrowed_bytes, fixed_control,
            WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        let failure = run(&contours, &plan, &cancelled, cancel.token(), || {
            check_clean(&cancelled);
            cancel.request_cancel();
        });
        assert_eq!(failure.unwrap_err().code, ErrorCode::Cancelled);
        assert_eq!(recognize_raw_contour_relation(&contours, cancel.token()).unwrap_err().code,
            ErrorCode::Cancelled);
        assert_eq!(recognize_raw_contour_relation(&contours, TOKEN).unwrap(), success);
    });
}
