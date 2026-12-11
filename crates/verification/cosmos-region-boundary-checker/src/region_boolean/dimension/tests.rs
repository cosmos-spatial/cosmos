use super::*;
use cosmos_foundation::{CancellationState, ErrorCode, ErrorStage};
use cosmos_pointset::create_point_set_i32;
use cosmos_pointset_checker::RawPoint32;
use cosmos_runtime::LedgerState;

#[test]
fn singleton_disk_dimension_observes_final_cancellation_under_small_budget() {
    let cancel = CancellationToken::empty();
    let point = |x| create_point_set_i32(&[RawPoint32::new(x, 0)]).unwrap();
    let construct = |x| crate::buffer_published_points(&point(x), 7, cancel, 0).unwrap();
    let [a, b] = [construct(0), construct(7)];
    let limit = super::super::WORKING_SET_LIMIT;
    let control = disk_dimension_control(0).unwrap();
    let ledger = pair_ledger(&a, &b, control).unwrap();
    let high = ledger.snapshot().high_water;
    let exact = limit - high;
    assert!(control < dimension_control_bytes().unwrap());
    assert_eq!(intersection_dimension_published_regions_with_outer_control(&a, &b, cancel, exact).unwrap(),
        RegionIntersectionDimension::Point);
    assert_eq!(intersection_dimension_published_regions_with_outer_control(&a, &b, cancel, exact + 1).unwrap_err().code,
        ErrorCode::BudgetExceeded);
    let state = CancellationState::new();
    // 上层实际持有的状态已登记。精准扣一次时，圆盘分支仍能在同一物理峰值通过。
    let resident = exact + state.token().borrowed_state_bytes() as u64;
    assert_eq!(intersection_dimension_published_regions_with_resident_control(&a, &b, state.token(), resident).unwrap(),
        RegionIntersectionDimension::Point);
    assert_eq!(intersection_dimension_published_regions_with_resident_control(&a, &b, state.token(), resident + 1)
        .unwrap_err().code, ErrorCode::BudgetExceeded);
    let error = run_disk_dimension([&a, &b], &ledger, state.token(), || state.request_cancel()).unwrap_err();
    assert_eq!((error.code, error.stage, error.input_index), (ErrorCode::Cancelled, Some(ErrorStage::Commit), None));
    let end = ledger.snapshot();
    assert_eq!((end.state, end.used, end.pending), (LedgerState::Sealed, end.exit, 0));
    std::println!("单圆盘维度查询峰值 {high} B（输入 {} B，固定控制 {control} B）", end.borrowed);
}

#[test]
fn singleton_disk_dimension_separates_recognition_from_fallback_admission() {
    use crate::{MaterialBooleanOperation::Intersection, boolean_published_regions};

    let cancel = CancellationToken::empty();
    let construct = |x| {
        let source = create_point_set_i32(&[RawPoint32::new(x, 0)]).unwrap();
        crate::buffer_published_points(&source, 7, cancel, 0).unwrap()
    };
    let [a, b] = [construct(0), construct(3)];
    let lens = boolean_published_regions(&a, &b, Intersection, cancel).unwrap();
    assert!(disk::possible(&lens) && disk::possible(&a));
    assert_eq!(intersection_dimension_published_regions(&a, &lens, cancel).unwrap(), RegionIntersectionDimension::Area);
    let state = CancellationState::new();
    let ledger = pair_ledger(&a, &lens, dimension_control_bytes().unwrap()).unwrap();
    assert_eq!(run_dimension([&a, &lens], &ledger, state.token(), || {}).unwrap(), RegionIntersectionDimension::Area);
    let exact = super::super::WORKING_SET_LIMIT - ledger.snapshot().high_water;
    // 圆盘识别未命中后使用完整上层账，包括已登记且未移交给通用路径的状态字节。
    assert_eq!(intersection_dimension_published_regions_with_resident_control(&a, &lens, state.token(), exact).unwrap(),
        RegionIntersectionDimension::Area);
    assert_eq!(intersection_dimension_published_regions_with_resident_control(&a, &lens, state.token(), exact + 1)
        .unwrap_err().code, ErrorCode::BudgetExceeded);
    for (before_recognition, stage) in [
        (true, ErrorStage::InputValidation),
        (false, ErrorStage::ResourceAdmission),
    ] {
        let state = CancellationState::new();
        if before_recognition { state.request_cancel(); }
        let ledger = pair_ledger(&a, &lens, disk_dimension_control(0).unwrap()).unwrap();
        let error = run_disk_dimension([&a, &lens], &ledger, state.token(), || {
            assert!(!before_recognition);
            state.request_cancel();
        }).unwrap_err();
        assert_eq!((error.code, error.stage, error.input_index), (ErrorCode::Cancelled, Some(stage), None));
        let end = ledger.snapshot();
        assert_eq!((end.state, end.used, end.pending), (LedgerState::Sealed, end.exit, 0));
    }
}
