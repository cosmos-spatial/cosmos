//! crate 外可见行为：真实来源、固定布局及未认证解码边界。

use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::{DirectedGraphSource as Source, DirectedTopologyCsrLayout as Layout, TopologyCsrCandidateView as View, EdgeKind};
use cosmos_index::Domain;

fn failure<T>(value: Result<T>) -> Error { value.err().expect("必须拒绝该输入") }

#[test]
fn isolated_vertex_self_loop_parallel_edges_and_input_order_survive() {
    let sources = [0,0,2,2];
    let targets = [1,1,2,0];
    let packed = [4,4,0,0,2,2,1,1,2,0,0,2,2,4,4,0,1,2,3];
    let source = Source::new(4,&sources,&targets,CancellationToken::empty()).unwrap();
    assert_eq!(source.vertex_domain().len(),4);
    assert_eq!(source.edge_domain().len(),4);
    assert_eq!(source.vertex_domain().position(3).unwrap().index(),3);
    let layout = Layout::new(4,4).unwrap();
    assert_eq!(layout.element_count(),19);
    assert_eq!(layout.allocation_layout().capacity(),19);
    assert_eq!(layout.allocation_layout().allocation_bytes(),152);
    let view = View::from_packed(&source,&packed,CancellationToken::empty()).unwrap();
    view.check_source(&source).unwrap();
    for edge in 0..4 {
        let position = source.edge_domain().position(edge).unwrap();
        assert_eq!(source.vertex_domain().resolve(source.edge_source(position).unwrap()).unwrap(),sources[edge as usize]);
        assert_eq!(source.vertex_domain().resolve(source.edge_target(position).unwrap()).unwrap(),targets[edge as usize]);
        assert_eq!(view.source_value(position).unwrap(),sources[edge as usize]);
        assert_eq!(view.target_value(position).unwrap(),targets[edge as usize]);
        assert_eq!(view.out_edge_value(edge).unwrap(),edge);
    }
    for (index,value) in [0,2,2,4,4].into_iter().enumerate() { assert_eq!(view.offset_value(index as u64).unwrap(),value); }
    assert_eq!(sources,[0,0,2,2]); assert_eq!(targets,[1,1,2,0]);
}

#[test]
fn empty_isolated_maximum_logical_domain_and_failures_are_distinct() {
    let empty = Source::new(0,&[],&[],CancellationToken::empty()).unwrap();
    let view = View::from_packed(&empty,&[0,0,0],CancellationToken::empty()).unwrap();
    assert_eq!(Layout::new(0,0).unwrap().element_count(),3);
    assert_eq!(view.offset_value(0).unwrap(),0);
    assert_eq!(failure(view.out_edge_value(0)),Error::new(ErrorCode::InternalInvariantViolation));
    let isolated = Source::new(3,&[],&[],CancellationToken::empty()).unwrap();
    let view = View::from_packed(&isolated,&[3,0,0,0,0,0],CancellationToken::empty()).unwrap();
    assert_eq!(view.offset_value(3).unwrap(),0);
    let maximum = Source::new(u64::MAX,&[u64::MAX-1],&[0],CancellationToken::empty()).unwrap();
    let edge = maximum.edge_domain().position(0).unwrap();
    assert_eq!(maximum.edge_source(edge).unwrap().index(),u64::MAX-1);
    assert_eq!(failure(Layout::new(u64::MAX,0)),Error::new(ErrorCode::RepresentationCapacityExceeded));
    assert_eq!(failure(Layout::new(0,u64::MAX)),Error::new(ErrorCode::RepresentationCapacityExceeded));
    assert_eq!(failure(Layout::new(0,u64::MAX/8)),Error::new(ErrorCode::RepresentationCapacityExceeded));
    assert_eq!(failure(Source::new(1,&[0],&[],CancellationToken::empty())),Error::new(ErrorCode::CandidateRejected));
    assert_eq!(failure(Source::new(0,&[0],&[0],CancellationToken::empty())),Error::new(ErrorCode::CandidateRejected));
    assert_eq!(failure(Source::new(1,&[1],&[0],CancellationToken::empty())),Error::new(ErrorCode::CandidateRejected));
    assert_eq!(failure(Source::new(1,&[0],&[1],CancellationToken::empty())),Error::new(ErrorCode::CandidateRejected));
    let state = CancellationState::new(); state.request_cancel();
    assert_eq!(failure(Source::new(0,&[],&[],state.token())),Error::new(ErrorCode::Cancelled));
    assert_eq!(failure(Source::new(0,&[0],&[],state.token())),Error::new(ErrorCode::Cancelled));
    assert_eq!(failure(View::from_packed(&empty,&[],state.token())),Error::new(ErrorCode::Cancelled));
}

#[test]
fn same_length_foreign_source_and_independent_edge_domain_are_rejected() {
    let sources = [0]; let targets = [0];
    let a = Source::new(1,&sources,&targets,CancellationToken::empty()).unwrap();
    let b = Source::new(1,&sources,&targets,CancellationToken::empty()).unwrap();
    let from_a = a.edge_domain().position(0).unwrap();
    assert_eq!(failure(b.edge_source(from_a)),Error::new(ErrorCode::ContractMismatch),"RED相同语义：同长外Source位置不得接纳");
    assert_eq!(failure(b.edge_target(from_a)),Error::new(ErrorCode::ContractMismatch));
    let external = Domain::<EdgeKind>::new(1);
    let external_position = external.position(0).unwrap();
    assert_eq!(failure(a.edge_source(external_position)),Error::new(ErrorCode::ContractMismatch));
    let view = View::from_packed(&a,&[1,1,0,0,0,1,0],CancellationToken::empty()).unwrap();
    assert_eq!(failure(view.check_source(&b)),Error::new(ErrorCode::ContractMismatch));
    assert_eq!(failure(view.source_value(b.edge_domain().position(0).unwrap())),Error::new(ErrorCode::ContractMismatch));
    assert_eq!(failure(view.target_value(external_position)),Error::new(ErrorCode::ContractMismatch));
    view.check_source(&a).unwrap();
    assert_eq!(view.source_value(from_a).unwrap(),0);
}

#[test]
fn exact_shape_and_headers_are_checked_without_certifying_csr_content() {
    let source = Source::new(2,&[0,1],&[1,0],CancellationToken::empty()).unwrap();
    let correct = [2,2,0,1,1,0,0,1,2,0,1];
    assert_eq!(failure(View::from_packed(&source,&correct[..10],CancellationToken::empty())),Error::new(ErrorCode::CandidateRejected));
    assert_eq!(failure(View::from_packed(&source,&[2,2,0,1,1,0,0,1,2,0,1,7],CancellationToken::empty())),Error::new(ErrorCode::CandidateRejected));
    assert_eq!(failure(View::from_packed(&source,&[3,2,0,1,1,0,0,1,2,0,1],CancellationToken::empty())),Error::new(ErrorCode::CandidateRejected));
    assert_eq!(failure(View::from_packed(&source,&[2,3,0,1,1,0,0,1,2,0,1],CancellationToken::empty())),Error::new(ErrorCode::CandidateRejected));
    for candidate in [
        [2,2,0,1,1,0,0,1,2,0,0], // 重复边号，漏边1。
        [2,2,0,1,1,0,0,1,2,1,0], // 两边放入错误的行。
        [2,2,0,1,1,0,0,1,1,0,1], // 末尾未覆盖完整边列。
        [2,2,1,1,1,0,0,1,2,0,1], // 候选端点与Source不同。
        [2,2,u64::MAX,1,1,0,7,2,1,0,u64::MAX], // 连原值范围/单调也未认证。
    ] {
        let view = View::from_packed(&source,&candidate,CancellationToken::empty()).unwrap();
        assert_eq!(view.source_value(source.edge_domain().position(0).unwrap()).unwrap(),candidate[2]);
        assert_eq!(view.offset_value(0).unwrap(),candidate[6]);
        assert_eq!(view.offset_value(2).unwrap(),candidate[8]);
        assert_eq!(view.out_edge_value(1).unwrap(),candidate[10]);
    }
    let view = View::from_packed(&source,&correct,CancellationToken::empty()).unwrap();
    assert_eq!(failure(view.offset_value(3)),Error::new(ErrorCode::InternalInvariantViolation));
    assert_eq!(failure(view.out_edge_value(2)),Error::new(ErrorCode::InternalInvariantViolation));
}
