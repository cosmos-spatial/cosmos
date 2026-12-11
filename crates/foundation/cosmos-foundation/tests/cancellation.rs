use cosmos_foundation::{CancellationState, CancellationToken};

#[test]
fn empty_and_copied_tokens_observe_monotone_request() {
    const EMPTY: CancellationToken<'static> = CancellationToken::empty();
    const STATE: CancellationState = CancellationState::new();
    let state = STATE;
    let token = state.token();
    let copied = token;
    let cloned = token.clone();
    assert!(!EMPTY.is_cancelled());
    assert!(!token.is_cancelled());
    state.request_cancel();
    state.request_cancel();
    assert!(token.is_cancelled());
    assert!(copied.is_cancelled());
    assert!(cloned.is_cancelled());
    assert!(!EMPTY.is_cancelled());
    assert!(!CancellationState::new().token().is_cancelled());
}

#[test]
fn scoped_thread_request_is_observed_after_join() {
    let state = CancellationState::new();
    let token = state.token();
    std::thread::scope(|scope| {
        // join 给出确定的完成同步；不以 sleep 或轮询碰运气代替线程证据。
        let requester = scope.spawn(|| state.request_cancel());
        requester.join().unwrap();
        assert!(token.is_cancelled());
    });
    assert!(state.token().is_cancelled());
}
