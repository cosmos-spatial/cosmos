mod support;
use cosmos_foundation::{CancellationState, CancellationToken, ErrorCode};
use cosmos_runtime::LedgerState;
use support::graph_round_trip;
const EMPTY: CancellationToken<'static> = CancellationToken::empty();

#[test]
fn full_worker_empty_isolated_and_hand_written_multigraph() {
    for (n,s,t,expected) in [
        (0,vec![],vec![],vec![0,0,0]),
        (3,vec![],vec![],vec![3,0,0,0,0,0]),
        (4,vec![2,0,2,2,0],vec![2,1,2,0,0],vec![4,5,2,0,2,2,0,2,1,2,0,0,0,2,2,5,5,1,4,0,2,3]),
    ] {
        let (outcome,snapshot) = graph_round_trip(n,&s,&t,0,EMPTY).unwrap();
        let result = outcome.unwrap_or_else(|error|panic!("应全组合成功：{error:?}"));
        assert_eq!(snapshot.state,LedgerState::ClosedWithResult);
        assert_eq!(result.packed(),expected);
        assert_eq!(s.len(),t.len());
    }
}

#[test]
fn full_worker_crosses_256_with_independent_closed_form_oracle() {
    let n = 257u64;
    let sources: Vec<u64> = (0..n).flat_map(|v|[v,v]).collect();
    let targets: Vec<u64> = (0..n).flat_map(|v|[v,(v+1)%n]).collect();
    // 每行恰两边且输入按行排列，偏移闭式为2v，边号闭式为原连续区间。
    let mut expected = vec![n,2*n];
    expected.extend((0..n).flat_map(|v|[v,v]));
    expected.extend((0..n).flat_map(|v|[v,(v+1)%n]));
    expected.extend((0..=n).map(|v|2*v));
    expected.extend(0..2*n);
    let (outcome,snapshot) = graph_round_trip(n,&sources,&targets,0,EMPTY).unwrap();
    let result = outcome.unwrap_or_else(|error|panic!("跨段完整worker应成功：{error:?}"));
    assert_eq!(result.packed(),expected);
    assert_eq!(sources.len(),514); assert_eq!(targets.len(),514);
    assert_eq!(snapshot.state,LedgerState::ClosedWithResult);
    println!("跨256完整组合 n=257 m=514 packed={} H={}",expected.len(),snapshot.high_water);
}

#[test]
fn entry_cancel_precedes_source_and_source_errors_precede_owned_storage() {
    let state = CancellationState::new(); state.request_cancel();
    let error = match graph_round_trip(0,&[1],&[],0,state.token()) { Err(error)=>error,Ok(_)=>panic!("入口必须取消") };
    assert_eq!(error.code,ErrorCode::Cancelled);
    let error = match graph_round_trip(0,&[1],&[],0,EMPTY) { Err(error)=>error,Ok(_)=>panic!("非法Source不可进入分配") };
    assert_eq!(error.code,ErrorCode::CandidateRejected);
}
