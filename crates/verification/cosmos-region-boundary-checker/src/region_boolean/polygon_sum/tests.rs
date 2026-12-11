use super::*;
use cosmos_foundation::{CancellationState, ErrorCode};
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_runtime::LedgerState;

pub(super) fn p([x, y]: [i32; 2]) -> Point {
    Point::try_from_i32(RawPoint32::new(x, y)).unwrap()
}

pub(super) fn unholed(points: &[Point]) -> Option<CdtInput<'_>> {
    Some(CdtInput {
        outer: points,
        holes: &[],
    })
}

#[test]
fn direct_convex_rejects_zero_sign_with_retained_nonzero_limbs() {
    let a = [[10, 10], [20, 10], [20, 20], [10, 20]].map(p);
    let b = [[1, 1], [4, 1], [4, 6], [1, 6]].map(p);
    let token = CancellationToken::empty();
    let inputs = [unholed(&a), unholed(&b)];
    let ledger = ResourceLedger::new(
        control::borrowed(inputs, token, 0).unwrap(),
        control::fixed(0).unwrap(),
        WORKING_SET_LIMIT,
        WORKING_SET_LIMIT,
    )
    .unwrap();
    let blocks = [
        blocks::certify(inputs[0], 4, None, &ledger, token).unwrap(),
        blocks::certify(inputs[1], 4, None, &ledger, token).unwrap(),
    ];
    let draft = draft::Draft::build(&blocks, &ledger, token)
        .unwrap()
        .verify(&blocks, token)
        .unwrap();
    drop(blocks);
    let convex = draft.single_convex_sum().unwrap();
    let prepared = crate::publication::convex_sum::prepare(&convex, &ledger, token, |words| {
        let first = words[0] as usize;
        assert_eq!(&words[first..first + 5], &[0, 1, 1, 1, 11]);
        words[first + 1] = 0;
    });
    assert_eq!(
        prepared.err().map(|error| error.code),
        Some(ErrorCode::CandidateRejected)
    );
}

#[test]
fn cancellation_inside_original_checked_embedding_is_input_validation() {
    let outer = [[0, 0], [20, 0], [20, 20], [0, 20]].map(p);
    let hole = [[6, 6], [14, 6], [14, 14], [6, 14]].map(p);
    let holes = [&hole[..]];
    let source = CdtInput {
        outer: &outer,
        holes: &holes,
    };
    let fixed = control::fixed(0).unwrap();
    let borrowed = control::borrowed([Some(source), None], CancellationToken::empty(), 0).unwrap();
    let account =
        || ResourceLedger::new(borrowed, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let state = CancellationState::new();
    let ledger = account();
    let error =
        original::verify(source, 8, &ledger, state.token(), || state.request_cancel()).unwrap_err();
    assert_eq!(
        (error.code, error.stage, error.input_index),
        (
            ErrorCode::Cancelled,
            Some(ErrorStage::InputValidation),
            None
        )
    );
    assert_eq!(
        (ledger.snapshot().used, ledger.snapshot().pending),
        (fixed, 0)
    );
    ledger.seal().unwrap();

    let tight = ResourceLedger::new(borrowed, fixed, fixed + borrowed, fixed + borrowed).unwrap();
    let error = original::verify(source, 8, &tight, CancellationToken::empty(), || {
        panic!("预算拒绝后不得检查")
    })
    .unwrap_err();
    assert_eq!((error.code, error.stage), (ErrorCode::BudgetExceeded, None));
}

#[test]
fn budget_minus_one_and_commit_cancellation_restore_one_ledger() {
    let a = [[0, 0], [20, 0], [20, 20], [0, 20]].map(p);
    let b = [[0, 0], [8, 0], [8, 8], [0, 8]].map(p);
    let hole = [[6, 6], [14, 6], [14, 14], [6, 14]].map(p);
    let holes = [&hole[..]];
    let inputs = [
        Some(CdtInput {
            outer: &a,
            holes: &holes,
        }),
        unholed(&b),
    ];
    let counts = [8, 4];
    let token = CancellationToken::empty();
    let fixed = control::fixed(0).unwrap();
    let borrowed = control::borrowed(inputs, token, 0).unwrap();
    let allocate = |limit| ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
    let success = allocate(WORKING_SET_LIMIT);
    let result = run(inputs, counts, &success, token, || {}).unwrap();
    let succeeded = success.snapshot();
    assert_eq!(
        (succeeded.state, result.edge_count()),
        (LedgerState::ClosedWithResult, 4)
    );
    let tight = allocate(succeeded.high_water - 1);
    assert_eq!(
        run(inputs, counts, &tight, token, || panic!("预算拒绝不得递交"))
            .err()
            .unwrap()
            .code,
        ErrorCode::BudgetExceeded
    );
    let state = CancellationState::new();
    let cancelled = allocate(WORKING_SET_LIMIT);
    let error = run(inputs, counts, &cancelled, state.token(), || {
        let now = cancelled.snapshot();
        assert_eq!(
            (now.state, now.used, now.pending),
            (LedgerState::Open, succeeded.used, 0)
        );
        state.request_cancel();
    })
    .err()
    .unwrap();
    assert_eq!(
        (error.code, error.stage, error.input_index),
        (ErrorCode::Cancelled, Some(ErrorStage::Commit), None)
    );
    for ledger in [&tight, &cancelled] {
        let now = ledger.snapshot();
        assert_eq!(
            (now.state, now.used, now.pending),
            (LedgerState::Sealed, fixed, 0)
        );
    }
    let alias = control::borrowed([inputs[0]; 2], token, 0).unwrap();
    let one = control::borrowed([inputs[0], None], token, 0).unwrap();
    assert_eq!(alias, one);
    println!(
        "含一原孔并等宽过滤，借用 {borrowed} B，受控峰值 {} B，独立结果 {} B；别名借用计一次",
        succeeded.high_water,
        succeeded.used - fixed
    );
}

#[test]
fn direct_and_general_publication_agree_and_bad_frozen_reference_is_rejected() {
    let a = [[0, 0], [5, 0], [4, 4], [-2, 2]].map(p);
    let b = [[1, 1], [3, 0], [4, 3], [2, 4], [0, 3]].map(p);
    let token = CancellationToken::empty();
    let inputs = [unholed(&a), unholed(&b)];
    let counts = [a.len(), b.len()];
    let fixed = control::fixed(0).unwrap();
    let borrowed = control::borrowed(inputs, token, 0).unwrap();
    let account =
        || ResourceLedger::new(borrowed, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
    let direct = run(inputs, counts, &account(), token, || {}).unwrap();
    let ledger = account();
    let blocks = [
        blocks::certify(inputs[0], counts[0], None, &ledger, token).unwrap(),
        blocks::certify(inputs[1], counts[1], None, &ledger, token).unwrap(),
    ];
    let draft = draft::Draft::build(&blocks, &ledger, token)
        .unwrap()
        .verify(&blocks, token)
        .unwrap();
    drop(blocks);
    let convex = draft.single_convex_sum().unwrap();
    let (vertices, ends) = draft.rings();
    let malformed = crate::publication::convex_sum::prepare(&convex, &ledger, token, |words| {
        let edge = words[vertices.len()] as usize;
        words[edge + 3] = words[edge + 3].wrapping_add(1); // 第一条真实边的后继改指另一条存在的边
    });
    assert_eq!(malformed.err().unwrap().code, ErrorCode::CandidateRejected);
    let prepared = adapt::with_lines(vertices, ends, &ledger, token, |contours, widths| {
        raw::prepare_accounted_filled_contours(
            contours,
            vertices.len(),
            widths,
            NonZero,
            &ledger,
            token,
        )
    })
    .unwrap();
    drop(draft);
    let general = prepared.finish(token).unwrap();
    assert_eq!(
        (direct.point_count(), direct.edge_count()),
        (general.point_count(), general.edge_count())
    );
    for id in 0..direct.edge_count() {
        let a = direct.edge(id).unwrap();
        let b = general.edge(id).unwrap();
        assert_eq!(
            (
                a.endpoints,
                a.walk,
                a.successor,
                a.left_component,
                a.right_component
            ),
            (
                b.endpoints,
                b.walk,
                b.successor,
                b.left_component,
                b.right_component
            )
        );
    }
    let delta = crate::region_boolean::boolean_published_regions(
        &direct,
        &general,
        cosmos_intersection::MaterialBooleanOperation::SymmetricDifference,
        token,
    )
    .unwrap();
    assert_eq!(delta.edge_count(), 0);
}

#[test]
fn complete_same_shape_frozen_payload_from_another_pair_is_rejected() {
    let a = [[10, 10], [20, 10], [20, 20], [10, 20]].map(p);
    let other = [[11, 10], [21, 10], [21, 20], [11, 20]].map(p);
    let b = [[1, 1], [4, 1], [4, 6], [1, 6]].map(p);
    let token = CancellationToken::empty();
    let inputs = [unholed(&a), unholed(&b)];
    let test_inputs = [unholed(&other), unholed(&b)];
    let borrowed = control::borrowed(inputs, token, 0).unwrap()
        + control::borrowed(test_inputs, token, 0).unwrap();
    let ledger = ResourceLedger::new(
        borrowed,
        control::fixed(0).unwrap(),
        WORKING_SET_LIMIT,
        WORKING_SET_LIMIT,
    )
    .unwrap();
    let generate = |inputs: [Option<CdtInput<'_>>; 2]| {
        let blocks = [
            blocks::certify(inputs[0], 4, None, &ledger, token).unwrap(),
            blocks::certify(inputs[1], 4, None, &ledger, token).unwrap(),
        ];
        draft::Draft::build(&blocks, &ledger, token)
            .unwrap()
            .verify(&blocks, token)
            .unwrap()
    };
    let alternative = generate(test_inputs);
    let correct = generate(inputs);
    let alternative = alternative.single_convex_sum().unwrap();
    let correct = correct.single_convex_sum().unwrap();
    let mut physical = std::vec::Vec::new();
    let valid = crate::publication::convex_sum::prepare(&alternative, &ledger, token, |words| {
        physical.extend_from_slice(words)
    })
    .unwrap();
    drop(valid);
    let invalid = crate::publication::convex_sum::prepare(&correct, &ledger, token, |words| {
        words.copy_from_slice(&physical)
    });
    assert_eq!(invalid.err().unwrap().code, ErrorCode::CandidateRejected);
    assert!(crate::publication::convex_sum::prepare(&correct, &ledger, token, |_| {}).is_ok());
}
