//! crate外原值oracle、真实来源身份、形状优先级、完整标记扫描及取消借用。

use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode};
use cosmos_graph_schema::{DirectedGraphSource, VertexU64PropertyView as Full, PartialVertexU64PropertyView as Partial};

fn error(code: ErrorCode) -> Error { Error::new(code) }

#[test]
fn exact_values_some_zero_missing_some_max_and_real_foreign_source_rejection() {
    let sources = [0,2];
    let targets = [1,2];
    let a = DirectedGraphSource::new(3,&sources,&targets,CancellationToken::empty()).unwrap();
    let b = DirectedGraphSource::new(3,&sources,&targets,CancellationToken::empty()).unwrap();
    let values = [0,u64::MAX,42];
    let partial_values = [u64::MAX,0,u64::MAX];
    let present = [1,1,0];
    let full = Full::from_source(&a,&values,CancellationToken::empty()).unwrap();
    let partial = Partial::from_source(&a,&present,&partial_values,CancellationToken::empty()).unwrap();
    assert_eq!(full.len(),3);
    assert_eq!(partial.len(),3);
    assert_eq!(full.check_source(&a),Ok(()));
    assert_eq!(partial.check_source(&a),Ok(()));
    assert_eq!(full.check_source(&b),Err(error(ErrorCode::ContractMismatch)));
    assert_eq!(partial.check_source(&b),Err(error(ErrorCode::ContractMismatch)));
    let full_expected = [0,u64::MAX,42];
    let partial_expected = [Some(u64::MAX),Some(0),None];
    for i in 0..3 {
        let own = a.vertex_domain().position(i as u64).unwrap();
        let foreign = b.vertex_domain().position(i as u64).unwrap();
        assert_eq!(full.read(own),Ok(full_expected[i]));
        assert_eq!(partial.read(own),Ok(partial_expected[i]));
        assert_eq!(full.read(foreign),Err(error(ErrorCode::ContractMismatch)));
        assert_eq!(partial.read(foreign),Err(error(ErrorCode::ContractMismatch)),"缺省项也先拒外域");
    }
    assert_eq!(a.vertex_domain().position(3).err(),Some(error(ErrorCode::InternalInvariantViolation)));
    let single = DirectedGraphSource::new(1,&[],&[],CancellationToken::empty()).unwrap();
    let missing = Partial::from_source(&single,&[0],&[u64::MAX],CancellationToken::empty()).unwrap();
    assert_eq!(missing.read(single.vertex_domain().position(0).unwrap()),Ok(None));
}

#[test]
fn empty_sources_keep_distinct_identity_and_zero_lengths() {
    let a = DirectedGraphSource::new(0,&[],&[],CancellationToken::empty()).unwrap();
    let b = DirectedGraphSource::new(0,&[],&[],CancellationToken::empty()).unwrap();
    let full = Full::from_source(&a,&[],CancellationToken::empty()).unwrap();
    let partial = Partial::from_source(&a,&[],&[],CancellationToken::empty()).unwrap();
    assert_eq!(full.len(),0);
    assert_eq!(partial.len(),0);
    assert_eq!(full.check_source(&a),Ok(()));
    assert_eq!(partial.check_source(&a),Ok(()));
    assert_eq!(full.check_source(&b),Err(error(ErrorCode::ContractMismatch)));
    assert_eq!(partial.check_source(&b),Err(error(ErrorCode::ContractMismatch)));
    assert_eq!(a.vertex_domain().position(0).err(),Some(error(ErrorCode::InternalInvariantViolation)));
}

#[test]
fn shape_marker_priority_and_public_257th_bad_marker_are_rejected() {
    let source = DirectedGraphSource::new(3,&[],&[],CancellationToken::empty()).unwrap();
    for values in [&[9_u64;2][..],&[9_u64;4][..]] {
        assert_eq!(Full::from_source(&source,values,CancellationToken::empty()).err(),Some(error(ErrorCode::CandidateRejected)));
        assert_eq!(Partial::from_source(&source,&[1;3],values,CancellationToken::empty()).err(),Some(error(ErrorCode::CandidateRejected)));
    }
    for present in [&[1_u8;2][..],&[1_u8;4][..],&[0_u8,2,1][..]] {
        assert_eq!(Partial::from_source(&source,present,&[9;3],CancellationToken::empty()).err(),Some(error(ErrorCode::CandidateRejected)));
    }
    let source257 = DirectedGraphSource::new(257,&[],&[],CancellationToken::empty()).unwrap();
    let values257 = [u64::MAX;257];
    let mut present257 = [1_u8;257];
    present257[256] = 2;
    assert_eq!(Partial::from_source(&source257,&present257,&values257,CancellationToken::empty()).err(),Some(error(ErrorCode::CandidateRejected)),
        "公有构造器必须进入第二段检查末标记，不能首256项后提前成功");
    present257[256] = 1;
    let partial = Partial::from_source(&source257,&present257,&values257,CancellationToken::empty()).unwrap();
    assert_eq!(partial.read(source257.vertex_domain().position(256).unwrap()),Ok(Some(u64::MAX)));
    let huge = DirectedGraphSource::new(u64::MAX,&[],&[],CancellationToken::empty()).unwrap();
    let expected = if usize::BITS >= 64 { ErrorCode::CandidateRejected } else { ErrorCode::RepresentationCapacityExceeded };
    assert_eq!(Full::from_source(&huge,&[],CancellationToken::empty()).err(),Some(error(expected)));
    assert_eq!(Partial::from_source(&huge,&[],&[],CancellationToken::empty()).err(),Some(error(expected)));
}

#[test]
fn constructors_cancel_before_empty_or_bad_shape_and_later_cancel_does_not_revoke_view() {
    let state = CancellationState::new();
    state.request_cancel();
    let source = DirectedGraphSource::new(1,&[],&[],CancellationToken::empty()).unwrap();
    let empty = DirectedGraphSource::new(0,&[],&[],CancellationToken::empty()).unwrap();
    for (actual,values,present) in [(&source,&[0_u64][..],&[1_u8][..]),
        (&source,&[][..],&[2_u8,2][..]),(&empty,&[][..],&[][..])] {
        assert_eq!(Full::from_source(actual,values,state.token()).err(),Some(error(ErrorCode::Cancelled)));
        assert_eq!(Partial::from_source(actual,present,values,state.token()).err(),Some(error(ErrorCode::Cancelled)));
    }
    let later = CancellationState::new();
    let full = Full::from_source(&source,&[u64::MAX],later.token()).unwrap();
    let partial = Partial::from_source(&source,&[1],&[0],later.token()).unwrap();
    later.request_cancel();
    let position = source.vertex_domain().position(0).unwrap();
    assert_eq!(full.read(position),Ok(u64::MAX));
    assert_eq!(partial.read(position),Ok(Some(0)));
}
