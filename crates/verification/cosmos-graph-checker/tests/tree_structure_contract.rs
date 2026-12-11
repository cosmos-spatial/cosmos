mod tree_support;
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode};
use cosmos_graph_checker::check_source_tree;
use cosmos_index::U64KeySource;
use tree_support::{Kind,driver::{self,round,rejected}};

#[test]
fn hand_written_independent_trees_and_equal_key_occurrences() {
    assert_eq!(round(&[],&[]),Ok(()));
    assert_eq!(round(&[9],&[0,0]),Ok(()));
    assert_eq!(round(&[9,9],&[1,0,1,2,0,0]),Ok(()));
    // 非堆顺序、左右号逆序且不平衡，直接手列，不消费 Producer 公式。
    assert_eq!(round(&[9;4],&[2,3,3,0,5,2,1,1,0,4,0,6,0,0]),Ok(()));
    rejected(&[9,9],&[1,0,0,2,0,0]);
    // 两个分支竞争合法后号4，不能只靠孩子范围检查。
    rejected(&[9;4],&[1,3,4,0,1,2,3,2,4,5,0,0,0,0]);
}

#[test]
fn full_257_nodes_and_last_repeated_leaf_are_distinguished() {
    let keys=[71;129];
    let mut words=driver::comb(keys.len());
    assert_eq!(words.len(),514);
    assert_eq!(round(&keys,&words),Ok(()));
    words[256]=words[255];
    rejected(&keys,&words);
}

#[test]
fn structural_fault_table_and_detached_cycle_return_original_frozen() {
    let keys=[8;3];
    let valid=[1,0,3,1,2,2,0,4,0,0];
    let mut cases=std::vec![valid[..9].to_vec(),[valid.as_slice(),&[0]].concat()];
    for (slot,value) in [(0,2),(0,0),(0,5),(2,2),(2,0),(2,5),(4,3),(4,1),(5,5),(7,2)] {
        let mut changed=valid; changed[slot]=value; cases.push(changed.to_vec());
    }
    // 父/叶覆盖可齐仍含脱根环，严格孩子顺序必须拒绝。
    cases.push(std::vec![0,2,1,1,2,0,3,4,0,0]);
    for words in cases {
        let source=U64KeySource::<Kind>::new(&keys).unwrap();
        let ledger=driver::ledger(&keys,&words,1);
        let owner=driver::frozen(&ledger,&words); let address=owner.as_slice().as_ptr();
        let capacity=owner.capacity();
        let scratch=driver::scratch(&ledger,keys.len());
        let (error,returned)=match check_source_tree(&source,owner,scratch,CancellationToken::empty()) {
            Err(pair)=>pair,Ok(_)=>panic!("错误候选必须拒绝：{words:?}"),
        };
        assert_eq!(error,Error::new(ErrorCode::CandidateRejected),"{words:?}");
        assert_eq!(returned.as_slice(),words); assert_eq!(returned.as_slice().as_ptr(),address);
        assert_eq!(returned.capacity(),capacity);
        assert_eq!(ledger.snapshot().used,driver::control()+8*words.len() as u64);
        drop(returned); ledger.seal().unwrap();
    }
}

#[test]
fn source_identity_including_empty_and_direct_entry_cancellation() {
    for (keys,words) in [(&[][..],&[][..]),(&[11,11][..],&[1,0,1,2,0,0][..])] {
        let source=U64KeySource::<Kind>::new(keys).unwrap();
        let other=U64KeySource::<Kind>::new(keys).unwrap();
        let ledger=driver::ledger(keys,words,if keys.is_empty(){0}else{1});
        let owner=driver::frozen(&ledger,words); let address=owner.as_slice().as_ptr();
        let checked=check_source_tree(&source,owner,driver::scratch(&ledger,keys.len()),CancellationToken::empty()).ok().expect("合法手列");
        assert_eq!(checked.packed_for(&other),Err(Error::new(ErrorCode::ContractMismatch)));
        assert_eq!(checked.packed_for(&source).unwrap(),words);
        assert_eq!(checked.packed_for(&source).unwrap().as_ptr(),address);
        drop(checked); ledger.seal().unwrap();
    }
    for (keys,words) in [(&[][..],&[][..]),(&[3][..],&[0][..])] {
        let source=U64KeySource::<Kind>::new(keys).unwrap();
        let ledger=driver::ledger(keys,words,if keys.is_empty(){0}else{1});
        let owner=driver::frozen(&ledger,words); let address=owner.as_slice().as_ptr();
        let scratch=driver::scratch(&ledger,keys.len());
        let state=CancellationState::new(); state.request_cancel();
        let (error,returned)=match check_source_tree(&source,owner,scratch,state.token()) {
            Err(pair)=>pair,Ok(_)=>panic!("入口取消必须优先于形状"),
        };
        assert_eq!(error,Error::new(ErrorCode::Cancelled));
        assert_eq!(returned.as_slice(),words); assert_eq!(returned.as_slice().as_ptr(),address);
        assert_eq!(ledger.snapshot().used,driver::control()+8*words.len() as u64);
        drop(returned); ledger.seal().unwrap();
    }
}
