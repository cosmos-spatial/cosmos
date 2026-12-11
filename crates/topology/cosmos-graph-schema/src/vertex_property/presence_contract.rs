//! 直接驱动构造器实际使用的步骤，确定性观察同一取消状态及游标边界。

use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode};
use crate::property_presence::{check_presence_step, read_presence};

#[test]
fn exact_256_boundary_and_same_state_cancelled_257_preserve_cursor() {
    let markers256 = [1_u8; 256];
    let state = CancellationState::new();
    let mut cursor = 0;
    let complete = check_presence_step(&markers256, &mut cursor, state.token()).unwrap();
    state.request_cancel();
    assert!(complete, "末步已完成，不追加尾观察");
    assert_eq!(cursor, 256);

    let markers257 = [1_u8; 257];
    let state = CancellationState::new();
    let mut cursor = 0;
    assert!(!check_presence_step(&markers257, &mut cursor, state.token()).unwrap());
    assert_eq!(cursor, 256);
    state.request_cancel();
    assert_eq!(check_presence_step(&markers257, &mut cursor, state.token()), Err(Error::new(ErrorCode::Cancelled)));
    assert_eq!(cursor, 256);
    assert!(check_presence_step(&markers257, &mut cursor, CancellationToken::empty()).unwrap());
    assert_eq!(cursor, 257);
    assert_eq!(markers257, [1; 257]);
}

#[test]
fn empty_step_bad_marker_and_internal_cursor_or_read_boundaries() {
    let mut cursor = 0;
    assert_eq!(check_presence_step(&[], &mut cursor, CancellationToken::empty()), Ok(true));
    assert_eq!(cursor, 0);
    let state = CancellationState::new();
    state.request_cancel();
    assert_eq!(check_presence_step(&[], &mut cursor, state.token()), Err(Error::new(ErrorCode::Cancelled)));
    cursor = 1;
    assert_eq!(check_presence_step(&[], &mut cursor, CancellationToken::empty()), Err(Error::new(ErrorCode::InternalInvariantViolation)));
    assert_eq!(cursor, 1);
    assert_eq!(read_presence(&[], 0), Err(Error::new(ErrorCode::InternalInvariantViolation)));
    let mut markers = [0_u8; 257];
    markers[256] = 2;
    cursor = 0;
    assert_eq!(check_presence_step(&markers, &mut cursor, CancellationToken::empty()), Ok(false));
    assert_eq!(cursor, 256);
    assert_eq!(check_presence_step(&markers, &mut cursor, CancellationToken::empty()), Err(Error::new(ErrorCode::CandidateRejected)));
    assert_eq!(cursor, 256, "坏标记不进入已证前缀");
}
