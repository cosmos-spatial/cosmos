//! 直接驱动构造器使用的生产 step，在步骤边界确定性请求取消。

use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode};
use super::step::source_step;

#[test]
fn complete_256_and_cancelled_257_preserve_exact_cursor_then_retry() {
    let sources256 = [0; 256];
    let targets256 = [0; 256];
    let state = CancellationState::new();
    let mut cursor = 0;
    let complete = source_step(1, &sources256, &targets256, &mut cursor, state.token()).unwrap();
    state.request_cancel();
    assert!(complete, "完整末步不再观察迟到取消");
    assert_eq!(cursor, 256);

    let sources257 = [0; 257];
    let targets257 = [0; 257];
    let state = CancellationState::new();
    let mut cursor = 0;
    assert!(!source_step(1, &sources257, &targets257, &mut cursor, state.token()).unwrap());
    assert_eq!(cursor, 256);
    state.request_cancel();
    assert_eq!(source_step(1, &sources257, &targets257, &mut cursor, state.token()).unwrap_err(), Error::new(ErrorCode::Cancelled));
    assert_eq!(cursor, 256);
    assert!(source_step(1, &sources257, &targets257, &mut cursor, CancellationToken::empty()).unwrap());
    assert_eq!(cursor, 257);
    assert_eq!(sources257, [0; 257]);
    assert_eq!(targets257, [0; 257]);
}

#[test]
fn invalid_second_endpoint_never_advances_that_edge_and_bad_cursor_is_iiv() {
    let sources = [0; 257];
    let mut targets = [0; 257];
    targets[256] = 1;
    let mut cursor = 0;
    assert!(!source_step(1, &sources, &targets, &mut cursor, CancellationToken::empty()).unwrap());
    assert_eq!(source_step(1, &sources, &targets, &mut cursor, CancellationToken::empty()).unwrap_err(), Error::new(ErrorCode::CandidateRejected));
    assert_eq!(cursor, 256, "两个端点均通过之后才推进游标");
    cursor = 258;
    assert_eq!(source_step(1, &sources, &targets, &mut cursor, CancellationToken::empty()).unwrap_err(), Error::new(ErrorCode::InternalInvariantViolation));
    assert_eq!(cursor, 258);
}
