use super::*;
use crate::region_boolean::polygon_sum::tests::p;
use cosmos_foundation::{CancellationState, ErrorCode, ErrorStage};
use cosmos_memory::typed_scratch_allocation_bytes;
use cosmos_pointset_checker::Point;

#[test]
fn directory_alias_requires_the_start_and_extent_of_a_complete_element() {
    let base = 4096;
    assert_eq!(size_of::<&[Point]>(), 16);
    assert!(same_directory_element([base, base + 32], base));
    assert!(!same_directory_element([base, base + 32], base + 8));
    assert!(same_directory_element([base, base + 32], base + 16));
    assert!(!same_directory_element([base, base + 24], base + 16));
}

#[test]
fn preparation_counts_live_borrowing_and_actual_table_before_allocation() {
    let outer = [[0, 0], [100, 0], [100, 20], [0, 20]].map(p);
    let holes: [[Point; 4]; 9] = core::array::from_fn(|i| {
        let x = 4 + (i as i32) * 6;
        [[x, 6], [x + 3, 6], [x + 3, 9], [x, 9]].map(p)
    });
    let directory = holes.each_ref().map(|ring| &ring[..]);
    let whole = CdtInput {
        outer: &outer,
        holes: &directory,
    };
    let tail = CdtInput {
        outer: &outer,
        holes: &directory[1..],
    };
    let inputs = [Some(whole), Some(tail)];
    let token = CancellationToken::empty();
    let expected = (size_of_val(&outer) + size_of_val(&holes) + size_of_val(&directory)) as u64;
    let table = typed_scratch_allocation_bytes::<Range>(directory.len() + 2).unwrap();
    let fixed = preparation_control();
    let used = expected + fixed + table;
    let actual = measure(inputs, token, 0, used, |ledger| {
        let snapshot = ledger.snapshot();
        assert_eq!(snapshot.borrowed, expected);
        assert_eq!(snapshot.high_water, used);
    })
    .unwrap();
    assert_eq!(actual, expected);
    assert_eq!(
        measure([Some(whole); 2], token, 0, used, |_| {}).unwrap(),
        expected
    );
    assert_eq!(
        measure(inputs, token, 0, used - 1, |_| panic!("地址表不应取得"))
            .unwrap_err()
            .code,
        ErrorCode::BudgetExceeded
    );

    let state = CancellationState::new();
    let actual = measure(inputs, state.token(), 0, used, |ledger| {
        assert_eq!(ledger.snapshot().high_water, used);
        state.request_cancel();
    })
    .unwrap_err();
    assert_eq!(
        (actual.code, actual.stage, actual.input_index),
        (
            ErrorCode::Cancelled,
            Some(ErrorStage::ResourceAdmission),
            None
        )
    );

    let plain = CdtInput {
        outer: &outer,
        holes: &[],
    };
    let small = size_of_val(&outer) as u64;
    let exact = measure([Some(plain); 2], token, 0, small + fixed, |ledger| {
        let snapshot = ledger.snapshot();
        assert_eq!(
            (snapshot.borrowed, snapshot.used, snapshot.high_water),
            (small, fixed, small + fixed)
        );
    })
    .unwrap();
    assert_eq!(exact, small);
    assert_eq!(
        measure([Some(plain); 2], token, 0, small + fixed - 1, |_| {})
            .unwrap_err()
            .code,
        ErrorCode::BudgetExceeded
    );
    println!(
        "准备大表输入 {expected} B、实际表 {table} B、总峰值 {used} B；小表输入 {small} B，连续共享外环/孔目录按并集计费"
    );
}
