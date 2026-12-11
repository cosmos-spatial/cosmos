use super::*;
use cosmos_foundation::CancellationState;
use cosmos_pointset_checker::{Point, RawPoint32};
use cosmos_region_boundary::DiskContactKind;
use cosmos_runtime::LedgerState;

fn disk(x: i32, y: i32, diameter_nm: u32) -> Disk {
    Disk { center: Point::try_from_i32(RawPoint32::new(x, y)).unwrap(), diameter_nm }
}

fn budget(input: &[Disk], limit: u64) -> ResourceLedger {
    ResourceLedger::new(size_of_val(input) as u64, control(0).unwrap(), limit, limit).unwrap()
}

#[test]
fn disk_contacts_rejects_omission_duplicate_wrong_source_and_wrong_kind() {
    let [outside, inside] = [DiskContactKind::ExternalTangent as u64, DiskContactKind::Crossing as u64];
    let input = [disk(0, 0, 3), disk(3, 0, 3), disk(6, 0, 3), disk(0, 0, 0)];
    let [p01, p12] = [1, (1u64 << 32) | 2];
    let cancel = CancellationToken::empty();
    check::frozen(&input, &[p01, outside, p12, outside], 2, cancel).unwrap();
    for false_output in [
        &[p01, outside][..], &[p01, outside, p01, outside], &[p01, inside, p12, outside],
        &[p01, outside, 3, outside], &[p01, outside, (1u64 << 32) | 99, outside],
    ] {
        assert_eq!(check::frozen(&input, false_output, 2, cancel).unwrap_err().code, ErrorCode::CandidateRejected);
    }

    // 注入应有数与共享枚举器少报一项等价的差异。空候选不能掩盖未消费的真实来源约束。
    let ledger = budget(&input, 1_000_000);
    let mut orders = Orders::build(&input, 3, &ledger, cancel).unwrap();
    let mut counts = count::expected(&input, &orders, &ledger, cancel).unwrap();
    counts.as_mut_slice()[2] += 1;
    assert_eq!(check::real_count(&input, &mut orders, counts.as_mut_slice(), 100, cancel).unwrap_err().code,
        ErrorCode::CandidateRejected);
}

#[test]
fn disk_contacts_dense_budget_atomic_sparse_capacity_and_final_cancel() {
    let dense = [disk(0, 0, 3); 128];
    let cancel = CancellationToken::empty();
    let tight = budget(&dense, 40_000);
    let error = run(&dense, &tight, cancel, || panic!("密集拒绝不得到达提交")).err().unwrap();
    assert_eq!((error.code, error.stage), (ErrorCode::BudgetExceeded, Some(ErrorStage::ResourceAdmission)));
    assert_eq!(tight.snapshot().state, LedgerState::Sealed);
    assert_eq!(tight.snapshot().used, tight.snapshot().exit);
    assert_eq!(tight.snapshot().pending, 0);

    let sparse: std::vec::Vec<_> = (0..4096).map(|x| disk(x * 4, 0, 3)).collect();
    let ledger = budget(&sparse, 1_100_000);
    let result = run(&sparse, &ledger, cancel, || {}).unwrap();
    assert!(result.is_empty());
    assert_eq!(result.cost().closed_box_pairs, 0);
    assert_eq!(result.cost().result_allocation_bytes, SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes());
    assert_eq!(ledger.snapshot().state, LedgerState::ClosedWithResult);

    let state = CancellationState::new();
    let source = [disk(0, 0, 3), disk(3, 0, 3)];
    let ledger = budget(&source, 1_000_000);
    let error = run(&source, &ledger, state.token(), || {
        let now = ledger.snapshot();
        assert_eq!(now.used - now.exit, CONTACT_BYTES + SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes());
        state.request_cancel();
    }).err().unwrap();
    assert_eq!((error.code, error.stage, error.input_index), (ErrorCode::Cancelled, Some(ErrorStage::Commit), None));
    assert_eq!(ledger.snapshot().state, LedgerState::Sealed);
    assert_eq!(ledger.snapshot().used, ledger.snapshot().exit);
    assert_eq!(ledger.snapshot().pending, 0);
}
