//! 独立手列全部期望；每例经真实 copy→freeze→完整 Checker，不调用 Producer。

use cosmos_foundation::{CancellationToken, Error, ErrorCode};
use cosmos_runtime::LedgerState;
mod support;
use support::host::checker_round_trip;

fn check_case(n:u64,sources:&[u64],targets:&[u64],words:&[u64],accepted:bool) {
    // 准备位于受控宿主之外；独立持有避免同值字面量合并后违反三份借用不重叠前件。
    let source_storage=sources.to_vec();
    let target_storage=targets.to_vec();
    let fixture_storage=words.to_vec();
    let (result,snapshot)=checker_round_trip(n,&source_storage,&target_storage,&fixture_storage,0,CancellationToken::empty()).unwrap();
    if accepted { result.unwrap(); } else { assert_eq!(result,Err(Error::new(ErrorCode::CandidateRejected))); }
    assert_eq!(snapshot.state,LedgerState::Sealed);
    assert_eq!(snapshot.pending,0); assert_eq!(snapshot.used,snapshot.exit);
}

#[test]
fn hand_listed_graph_empty_isolated_self_loops_and_parallel_edges() {
    let sources=[2,0,2,2,0,2];
    let targets=[2,1,2,0,1,3];
    let words=[4,6,2,0,2,2,0,2,2,1,2,0,1,3,0,2,2,6,6,1,4,0,2,3,5];
    check_case(4,&sources,&targets,&words,true);
    check_case(0,&[],&[],&[0,0,0],true);
    check_case(3,&[],&[],&[3,0,0,0,0,0],true);
    check_case(1,&[0,0],&[0,0],&[1,2,0,0,0,0,0,2,0,1],true);
}

#[test]
fn full_entry_cross_256_is_strict_and_all_empty_rows_are_visited() {
    let sources=[0u64;256];
    let targets=[0u64;256];
    let mut words=[0u64;772];
    words[0]=1; words[1]=256; words[515]=256;
    for edge in 0..256 { words[516+edge]=edge as u64; }
    check_case(1,&sources,&targets,&words,true);
    words[771]=254;
    check_case(1,&sources,&targets,&words,false);
    let mut empty=[0u64;303]; empty[0]=300;
    check_case(300,&[],&[],&empty,true);
    // 尾部坏边界在第二次 offsets_step 才可见，不能只覆盖第一步。
    empty[302]=1;
    check_case(300,&[],&[],&empty,false);
}

#[test]
fn grouped_independent_counterexamples_cover_shape_offsets_endpoints_and_bijection() {
    let sources=[0,1]; let targets=[1,0];
    let good=[2,2,0,1,1,0,0,1,2,0,1];
    check_case(2,&sources,&targets,&[3,2,0,1,1,0,0,1,2,0,1],false);
    check_case(2,&sources,&targets,&[2,3,0,1,1,0,0,1,2,0,1],false);
    check_case(2,&sources,&targets,&good[..10],false);
    // 以下分别为首非0、末非m、下降及中间超m；均为独立手列候选。
    for words in [
        [2,2,0,1,1,0,1,1,2,0,1],
        [2,2,0,1,1,0,0,1,1,0,1],
        [2,2,0,1,1,0,0,2,1,0,1],
        [2,2,0,1,1,0,0,3,2,0,1],
        [2,2,0,1,1,0,0,1,2,0,2],
        [2,2,1,1,1,0,0,1,2,0,1],
        [2,2,0,1,0,0,0,1,2,0,1],
        [2,2,0,1,1,0,0,1,2,0,0],
    ] { check_case(2,&sources,&targets,&words,false); }
    // 三行让下降发生于中间；不能仅由末值错误的反例覆盖单调条件。
    check_case(3,&sources,&targets,&[3,2,0,1,1,0,0,2,1,2,0,1],false);
    check_case(1,&[0,0],&[0,0],&[1,2,0,0,0,0,0,2,0,0],false);
    check_case(1,&[0,0],&[0,0],&[1,2,0,0,0,0,0,2,1,0],false);
}
