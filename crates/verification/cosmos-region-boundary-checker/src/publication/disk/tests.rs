use super::*;
use cosmos_foundation::ErrorCode;
use cosmos_pointset::create_point_set_i32;
use cosmos_pointset_checker::RawPoint32;
use cosmos_runtime::LedgerState;

#[test]
fn singleton_disk_rejects_wrong_frozen_source_or_noncanonical_sign() {
    let source = create_point_set_i32(&[RawPoint32::new(12, 0)]).unwrap();
    let cancel = CancellationToken::empty();
    for (record, field, invalid) in [(0, 1, 0), (2, 10, 13), (3, 6, 1)] {
        let ledger = ResourceLedger::new(source.borrowed_bytes().unwrap(), control_bytes().unwrap(), u64::MAX, u64::MAX).unwrap();
        let error = prepare(&source, 5, &ledger, cancel, |words| {
            let offset = words[record] as usize + field;
            assert_ne!(words[offset], invalid);
            words[offset] = invalid;
        }).err().unwrap();
        assert_eq!(error.code, ErrorCode::CandidateRejected);
        ledger.seal().unwrap();
        let end = ledger.snapshot();
        assert_eq!((end.state, end.used, end.pending), (LedgerState::Sealed, end.exit, 0));
    }
    // 整个候选仍是规范圆盘，只将真实圆心从 12 换成 13。仅检查几何自洽不能签发。
    let other = Point::try_from_i32(RawPoint32::new(13, 0)).unwrap();
    let ledger = ResourceLedger::new(source.borrowed_bytes().unwrap(), control_bytes().unwrap(), u64::MAX, u64::MAX).unwrap();
    let error = prepare(&source, 5, &ledger, cancel, |words| {
        assert_eq!(write(other, 5, Some(words), cancel).unwrap(), words.len());
        let forged = Payload { shape: DISK_SHAPE, words };
        assert_eq!(identify::disk(&forged, cancel).unwrap().unwrap().terms(), (13, 0, 5));
    }).err().unwrap();
    assert_eq!(error.code, ErrorCode::CandidateRejected);
    ledger.seal().unwrap();
}

#[test]
fn singleton_disk_largest_odd_radius_reads_three_limb_square() {
    let source = create_point_set_i32(&[RawPoint32::new(1_000_000_000, -1_000_000_000)]).unwrap();
    let cancel = CancellationToken::empty();
    let limit = u64::MAX;
    let ledger = ResourceLedger::new(source.borrowed_bytes().unwrap(), control_bytes().unwrap(), limit, limit).unwrap();
    let radius = MAX_TWICE_RADIUS - 1;
    let region = prepare(&source, radius, &ledger, cancel, |_| {}).unwrap().finish(cancel).unwrap();
    let disk = identify(&region, cancel).unwrap().unwrap();
    assert_eq!(disk.terms(), (1_000_000_000, -1_000_000_000, radius));
    let crate::PublishedRegionGeometry::Arc { radius_squared, .. } = region.edge(1).unwrap().geometry else {
        panic!("应保留解析半圆");
    };
    assert_eq!(radius_squared.numerator_limbs().len(), 3);
    assert_eq!(radius_squared.denominator_limbs(), &[4]);
}
