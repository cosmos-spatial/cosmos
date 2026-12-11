//! 直接调用生产共用步进，确定性验证256项段边界及失败游标。

use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use crate::{Domain, check_relation_structure};
use super::{offsets_step::offsets_step, targets_step::targets_step};

#[test]
fn origins_read_both_actual_domains_including_empty_and_count_occurrences() {
    let source=Domain::<u8>::new(1);let foreign_source=Domain::<u8>::new(1);
    let ra=Domain::<u16>::new(0);let rb=Domain::<u16>::new(0);
    let relation=check_relation_structure(&source,&ra,&[0,0],&[],CancellationToken::empty()).unwrap();
    assert_eq!(relation.check_domains(&source,&ra),Ok(()));
    assert_eq!(relation.check_domains(&foreign_source,&ra).unwrap_err().code,ErrorCode::ContractMismatch);
    assert_eq!(relation.check_domains(&source,&rb).unwrap_err().code,ErrorCode::ContractMismatch);
    assert_eq!(relation.total_target_count(),Ok(0));
    let r=Domain::<u16>::new(1);
    let relation=check_relation_structure(&source,&r,&[0,3],&[0,0,0],CancellationToken::empty()).unwrap();
    assert_eq!(relation.total_target_count(),Ok(3));
    let empty=Domain::<u8>::new(0);let other=Domain::<u8>::new(0);
    let relation=check_relation_structure(&empty,&ra,&[0],&[],CancellationToken::empty()).unwrap();
    assert_eq!(relation.check_domains(&other,&ra).unwrap_err().code,ErrorCode::ContractMismatch);
    assert_eq!(relation.check_domains(&empty,&rb).unwrap_err().code,ErrorCode::ContractMismatch);
}

#[test]
fn offsets_cancel_after_256_preserves_cursor_and_full_retry() {
    let offsets = [0_u64; 258];
    let state = CancellationState::new();
    let mut next = 1;
    let mut previous = 0;
    assert!(!offsets_step(&offsets,0,&mut next,&mut previous,state.token()).unwrap());
    assert_eq!((next,previous),(257,0));
    state.request_cancel();
    assert_eq!(offsets_step(&offsets,0,&mut next,&mut previous,state.token()).unwrap_err().code,ErrorCode::Cancelled);
    assert_eq!((next,previous),(257,0));
    let source = Domain::<u8>::new(257);
    let target = Domain::<u16>::new(0);
    assert_eq!(check_relation_structure(&source,&target,&offsets,&[],state.token()).err().unwrap().code,ErrorCode::Cancelled);
    let view = check_relation_structure(&source,&target,&offsets,&[],CancellationToken::empty()).unwrap();
    assert_eq!(view.target_count(source.position(256).unwrap()).unwrap(),0);
}

#[test]
fn targets_cancel_after_256_preserves_cursor_and_full_retry() {
    let targets = [0_u64; 257];
    let state = CancellationState::new();
    let mut next = 0;
    assert!(!targets_step(&targets,1,&mut next,state.token()).unwrap());
    assert_eq!(next,256);
    state.request_cancel();
    assert_eq!(targets_step(&targets,1,&mut next,state.token()).unwrap_err().code,ErrorCode::Cancelled);
    assert_eq!(next,256);
    let source = Domain::<u8>::new(1);
    let target = Domain::<u16>::new(1);
    let offsets = [0,257];
    assert_eq!(check_relation_structure(&source,&target,&offsets,&targets,state.token()).err().unwrap().code,ErrorCode::Cancelled);
    let view = check_relation_structure(&source,&target,&offsets,&targets,CancellationToken::empty()).unwrap();
    assert_eq!(view.target_at(source.position(0).unwrap(),256).unwrap().index(),0);
}

#[test]
fn failing_item_does_not_advance_and_private_cursor_corruption_is_iiv() {
    let mut next = 1;
    let mut previous = 0;
    assert_eq!(offsets_step(&[0,2,1,3],3,&mut next,&mut previous,CancellationToken::empty()).unwrap_err().code,ErrorCode::CandidateRejected);
    assert_eq!((next,previous),(2,2));
    let mut next = 0;
    assert_eq!(targets_step(&[0,1],1,&mut next,CancellationToken::empty()).unwrap_err().code,ErrorCode::CandidateRejected);
    assert_eq!(next,1);
    let mut previous = 0;
    next = 0;
    assert_eq!(offsets_step(&[0],0,&mut next,&mut previous,CancellationToken::empty()).unwrap_err().code,ErrorCode::InternalInvariantViolation);
    next = 2;
    assert_eq!(targets_step(&[0],1,&mut next,CancellationToken::empty()).unwrap_err().code,ErrorCode::InternalInvariantViolation);
}
