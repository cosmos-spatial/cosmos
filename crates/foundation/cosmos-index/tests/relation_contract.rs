//! 一般关系的独立手列行序列、双域身份、拒绝边界及取消优先级。

use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, Result};
use cosmos_index::{Domain, check_relation_structure};

struct Source;
struct Target;

fn assert_error<T>(result: Result<T>, code: ErrorCode) {
    match result {
        Err(error) => assert_eq!(error,Error::new(code)),
        Ok(_) => panic!("应拒绝为 {code:?}"),
    }
}

#[test]
fn explicit_ordered_rows_preserve_empty_repeats_and_uncovered_targets() {
    let source = Domain::<Source>::new(3);
    let target = Domain::<Target>::new(5);
    let offsets = [0,2,2,5];
    let targets = [4,1,4,0,2];
    let expected: [&[u64];3] = [&[4,1],&[],&[4,0,2]];
    let view = check_relation_structure(&source,&target,&offsets,&targets,CancellationToken::empty()).unwrap();
    assert_eq!(view.len(),3);
    for (row, sequence) in expected.iter().enumerate() {
        let position = source.position(row as u64).unwrap();
        assert_eq!(view.target_count(position).unwrap(),sequence.len() as u64);
        for (occurrence,&expected_target) in sequence.iter().enumerate() {
            let actual = view.target_at(position,occurrence as u64).unwrap();
            assert_eq!(target.resolve(actual).unwrap(),expected_target);
        }
    }
    assert_eq!(offsets,[0,2,2,5]);
    assert_eq!(targets,[4,1,4,0,2]);
}

#[test]
fn self_relation_empty_source_and_all_empty_rows_are_accepted() {
    let domain = Domain::<Source>::new(2);
    let view = check_relation_structure(&domain,&domain,&[0,2,3],&[1,1,0],CancellationToken::empty()).unwrap();
    assert_eq!(domain.resolve(view.target_at(domain.position(0).unwrap(),1).unwrap()).unwrap(),1);
    let empty = Domain::<Source>::new(0);
    let target = Domain::<Target>::new(3);
    assert_eq!(check_relation_structure(&empty,&target,&[0],&[],CancellationToken::empty()).unwrap().len(),0);
    let zero = Domain::<Target>::new(0);
    let view = check_relation_structure(&domain,&zero,&[0,0,0],&[],CancellationToken::empty()).unwrap();
    assert_eq!(view.target_count(domain.position(1).unwrap()).unwrap(),0);
    assert_error(view.target_at(domain.position(1).unwrap(),0),ErrorCode::InternalInvariantViolation);
}

#[test]
fn every_structural_boundary_and_unrepresentable_count_is_rejected() {
    let source = Domain::<Source>::new(3);
    let target = Domain::<Target>::new(3);
    for offsets in [&[0,1,3][..],&[0,1,2,3,3],&[1,1,2,3],&[0,1,2,2],&[0,2,1,3],&[0,4,4,3]] {
        assert_error(check_relation_structure(&source,&target,offsets,&[0,1,2],CancellationToken::empty()),ErrorCode::CandidateRejected);
    }
    for targets in [[0,3,2],[0,u64::MAX,2]] {
        assert_error(check_relation_structure(&source,&target,&[0,1,2,3],&targets,CancellationToken::empty()),ErrorCode::CandidateRejected);
    }
    let huge = Domain::<Source>::new(u64::MAX);
    assert_error(check_relation_structure(&huge,&target,&[],&[],CancellationToken::empty()),ErrorCode::RepresentationCapacityExceeded);
    let state = CancellationState::new(); state.request_cancel();
    assert_error(check_relation_structure(&huge,&target,&[],&[],state.token()),ErrorCode::Cancelled);
    let empty = Domain::<Source>::new(0);
    assert_error(check_relation_structure(&empty,&target,&[0],&[],state.token()),ErrorCode::Cancelled);
}

#[test]
fn actual_domain_identity_and_occurrence_bounds_have_exact_errors() {
    let source = Domain::<Source>::new(1);
    let foreign_source = Domain::<Source>::new(1);
    let target = Domain::<Target>::new(2);
    let foreign_target = Domain::<Target>::new(2);
    let view = check_relation_structure(&source,&target,&[0,2],&[1,0],CancellationToken::empty()).unwrap();
    assert_error(view.target_count(foreign_source.position(0).unwrap()),ErrorCode::ContractMismatch);
    assert_error(view.target_at(foreign_source.position(0).unwrap(),u64::MAX),ErrorCode::ContractMismatch);
    let position = source.position(0).unwrap();
    assert_error(view.target_at(position,2),ErrorCode::InternalInvariantViolation);
    assert_error(view.target_at(position,u64::MAX),ErrorCode::InternalInvariantViolation);
    let returned = view.target_at(position,0).unwrap();
    assert_eq!(target.resolve(returned).unwrap(),1);
    assert_error(foreign_target.resolve(returned),ErrorCode::ContractMismatch);
}
