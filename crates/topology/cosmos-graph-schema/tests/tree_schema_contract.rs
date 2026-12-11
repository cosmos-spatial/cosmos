//! 两列未认证解释、真实Source身份、直接取消和独立容量边界。

use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode};
use cosmos_graph_schema::{SourceTreeLayout as Layout, SourceTreeCandidateView as View};
use cosmos_index::U64KeySource;

enum Kind {}
fn err(code: ErrorCode) -> Error { Error::new(code) }

#[test]
fn empty_single_and_duplicate_keys_preserve_two_exact_columns() {
    let empty = U64KeySource::<Kind>::new(&[]).unwrap();
    let view = View::from_packed(&empty,&[],CancellationToken::empty()).unwrap();
    assert_eq!(view.node_count(),0);
    assert_eq!(view.check_source(&empty),Ok(()));
    for node in [0,usize::MAX] {
        assert_eq!(view.left_or_source_value(node),Err(err(ErrorCode::InternalInvariantViolation)));
        assert_eq!(view.right_value(node),Err(err(ErrorCode::InternalInvariantViolation)));
    }
    let single = U64KeySource::<Kind>::new(&[u64::MAX]).unwrap();
    let view = View::from_packed(&single,&[0,0],CancellationToken::empty()).unwrap();
    assert_eq!(view.node_count(),1);
    assert_eq!(view.left_or_source_value(0),Ok(0));
    assert_eq!(view.right_value(0),Ok(0));
    let repeated = U64KeySource::<Kind>::new(&[7,7]).unwrap();
    let packed = [1,0,1,2,0,0];
    let view = View::from_packed(&repeated,&packed,CancellationToken::empty()).unwrap();
    assert_eq!(view.node_count(),3,"等键出现不去重");
    for (node,(left,right)) in [(1,2),(0,0),(1,0)].into_iter().enumerate() {
        assert_eq!(view.left_or_source_value(node),Ok(left));
        assert_eq!(view.right_value(node),Ok(right));
    }
    for node in [view.node_count(),usize::MAX] {
        assert_eq!(view.left_or_source_value(node),Err(err(ErrorCode::InternalInvariantViolation)));
        assert_eq!(view.right_value(node),Err(err(ErrorCode::InternalInvariantViolation)));
    }
}

#[test]
fn same_length_equal_keys_different_real_source_is_rejected() {
    let keys_a = [9,9];
    let keys_b = [9,9];
    let source_a = U64KeySource::<Kind>::new(&keys_a).unwrap();
    let source_b = U64KeySource::<Kind>::new(&keys_b).unwrap();
    let packed = [1,0,1,2,0,0];
    let view = View::from_packed(&source_a,&packed,CancellationToken::empty()).unwrap();
    assert_eq!(view.check_source(&source_a),Ok(()));
    assert_eq!(view.check_source(&source_b),Err(err(ErrorCode::ContractMismatch)));
    let rebound_now = View::from_packed(&source_b,&packed,CancellationToken::empty()).unwrap();
    assert_eq!(rebound_now.check_source(&source_b),Ok(()),"建立当前解释不证明未保存的生产历史");
}

#[test]
fn wrong_lengths_reject_but_correct_length_bad_tree_remains_readable() {
    let source = U64KeySource::<Kind>::new(&[5,5]).unwrap();
    let words = [u64::MAX,91,92,93,94,95,96];
    for packed in [&words[..5],&words[..7]] {
        assert_eq!(View::from_packed(&source,packed,CancellationToken::empty()).err(),Some(err(ErrorCode::CandidateRejected)));
    }
    let view = View::from_packed(&source,&words[..6],CancellationToken::empty()).unwrap();
    assert_eq!(view.left_or_source_value(0),Ok(u64::MAX));
    assert_eq!(view.right_value(0),Ok(93));
    assert_eq!(view.left_or_source_value(2),Ok(92));
    assert_eq!(view.right_value(2),Ok(95));
    let empty = U64KeySource::<Kind>::new(&[]).unwrap();
    assert_eq!(View::from_packed(&empty,&[0],CancellationToken::empty()).err(),Some(err(ErrorCode::CandidateRejected)));
}

#[test]
fn direct_view_entry_observes_cancel_before_empty_or_bad_shape() {
    let state = CancellationState::new();
    state.request_cancel();
    let empty = U64KeySource::<Kind>::new(&[]).unwrap();
    let nonempty = U64KeySource::<Kind>::new(&[17]).unwrap();
    assert_eq!(View::from_packed(&empty,&[],state.token()).err(),Some(err(ErrorCode::Cancelled)));
    assert_eq!(View::from_packed(&nonempty,&[0],state.token()).err(),Some(err(ErrorCode::Cancelled)));
}

#[test]
fn layout_extremes_match_independent_u128_without_giant_slices() {
    let max_words = (isize::MAX as u128)/8;
    let last_n = (max_words+2)/4;
    for n in [0,1,2,257,last_n as u64,(last_n+1) as u64,u64::MAX/2,u64::MAX] {
        let count = u128::from(n);
        let nodes = if n == 0 { 0 } else { 2*count-1 };
        let words = 2*nodes;
        let bytes = 8*words;
        let representable = nodes <= usize::MAX as u128 && words <= usize::MAX as u128
            && words <= u128::from(u64::MAX) && bytes <= isize::MAX as u128;
        match Layout::new(n) {
            Ok(layout) => {
                assert!(representable,"不应接受n={n}");
                assert_eq!(layout.node_count() as u128,nodes);
                assert_eq!(layout.element_count() as u128,words);
                let allocation = layout.allocation_layout();
                assert_eq!(allocation.capacity() as u128,words);
                assert_eq!(u128::from(allocation.allocation_bytes()),bytes);
            }
            Err(error) => {
                assert!(!representable,"不应拒绝n={n}");
                assert_eq!(error,err(ErrorCode::RepresentationCapacityExceeded));
            }
        }
    }
}
