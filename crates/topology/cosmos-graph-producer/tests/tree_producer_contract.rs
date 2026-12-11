//! 直接公开入口：手列完整结果、跨三步独立逆关系oracle和取消优先级。

use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode};
use cosmos_graph_schema::SourceTreeLayout;
use cosmos_graph_producer::build_source_tree;
use cosmos_index::U64KeySource;
use cosmos_memory::{BufferLayout, Building, OwnedBuffer};

#[path = "tree_support/oracle.rs"]
mod oracle;

struct Kind;

#[test]
fn hand_listed_empty_singleton_two_and_equal_three_sources() {
    let cases: &[(&[u64],&[u64])] = &[
        (&[],&[]),
        (&[u64::MAX],&[0,0]),
        (&[23,23],&[1,0,1,2,0,0]),
        (&[7,7,7],&[1,3,0,1,2,2,4,0,0,0]),
    ];
    for &(keys,expected) in cases {
        let before = keys.to_vec();
        let source = U64KeySource::<Kind>::new(keys).unwrap();
        let layout = SourceTreeLayout::new(source.len()).unwrap();
        let mut owner = OwnedBuffer::<u64,Building>::try_allocate(layout.allocation_layout()).unwrap();
        assert_eq!(build_source_tree(&source,&mut owner.loan(),CancellationToken::empty()),Ok(()));
        assert_eq!(owner.as_slice(),expected);
        assert_eq!(owner.len(),layout.element_count());
        assert_eq!(owner.capacity(),layout.element_count());
        assert_eq!(keys,before);
        oracle::verify_heap_packed(keys,owner.as_slice());
        println!("07B手列 n={} packed={:?}",keys.len(),owner.as_slice());
    }
    // n3先遍历左子树得到来源1、2，再到右叶来源0，不承诺输入DFS顺序。
    let packed = cases[3].1;
    assert_eq!([packed[3],packed[4],packed[2]],[1,2,0]);
}

#[test]
fn full_public_build_129_sources_257_nodes_514_words_inverse_oracle() {
    let keys = vec![7_u64;129];
    let source = U64KeySource::<Kind>::new(&keys).unwrap();
    let layout = SourceTreeLayout::new(source.len()).unwrap();
    let mut owner = OwnedBuffer::<u64,Building>::try_allocate(layout.allocation_layout()).unwrap();
    assert_eq!(build_source_tree(&source,&mut owner.loan(),CancellationToken::empty()),Ok(()));
    assert_eq!(owner.len(),514);
    oracle::verify_heap_packed(&keys,owner.as_slice());
    assert_eq!(keys,vec![7_u64;129]);
    println!("07B完整公开build n=129 N=257 words=514：三步完成，第二步跨left/right列；全结果逆父/奇偶/父覆盖/源逆关系通过");
}

#[test]
fn direct_entry_cancel_empty_and_cancel_with_short_capacity_preserve_sentinel() {
    let state = CancellationState::new();
    state.request_cancel();
    let empty = U64KeySource::<Kind>::new(&[]).unwrap();
    let keys = [23,23];
    let nonempty = U64KeySource::<Kind>::new(&keys).unwrap();
    let mut owner = OwnedBuffer::<u64,Building>::try_allocate(BufferLayout::for_capacity(2).unwrap()).unwrap();
    {
        let mut loan = owner.loan();
        loan.append(91).unwrap();
        loan.append(92).unwrap();
        assert_eq!(build_source_tree(&empty,&mut loan,state.token()),Err(Error::new(ErrorCode::Cancelled)));
        assert_eq!(loan.as_slice(),&[91,92]);
        assert_eq!(build_source_tree(&nonempty,&mut loan,state.token()),Err(Error::new(ErrorCode::Cancelled)));
        assert_eq!(loan.as_slice(),&[91,92]);
        assert_eq!(build_source_tree(&nonempty,&mut loan,CancellationToken::empty()),
            Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
        assert_eq!(loan.as_slice(),&[91,92]);
        // 新的未取消空调用确实执行truncate0，容量仍为2。
        assert_eq!(build_source_tree(&empty,&mut loan,CancellationToken::empty()),Ok(()));
        assert_eq!(loan.len(),0);
        assert_eq!(loan.capacity(),2);
    }
    println!("07B直接公开入口TG1：空源提前取消、非空+容量不足+提前取消均Cancelled且哨兵保持；无取消容量不足为容量错误");
}
