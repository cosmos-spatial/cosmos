mod read_support;
use cosmos_foundation::{CancellationState,Error,ErrorCode};
use cosmos_graph_checker::check_source_tree;
use cosmos_index::U64KeySource;
use read_support::{driver,host::read_probe,Kind,ReadProbe};

#[test]
fn existing_live_tree_reads_keep_ledger_owner_and_payload_unchanged() {
    let keys=[23,23];let words=[1,0,1,2,0,0];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();let foreign=U64KeySource::<Kind>::new(&keys).unwrap();
    let ledger=driver::ledger::<Kind>(&keys,&words);let checked=driver::checked(&source,&ledger,&words);
    let before=ledger.snapshot();let payload=checked.packed_for(&source).unwrap();let original_ptr=payload.as_ptr();
    assert_eq!(read_probe(&checked,&source,0),Ok(ReadProbe::Branch{left:1,right:2}));
    assert_eq!(read_probe(&checked,&source,1),Ok(ReadProbe::Leaf{key:23}));
    assert_eq!(read_probe(&checked,&source,2),Ok(ReadProbe::Leaf{key:23}));
    assert_eq!(read_probe(&checked,&foreign,1),Err(Error::new(ErrorCode::ContractMismatch)));
    // Branch不消费外Source；宿主不声称它已经核对外Source身份。
    assert_eq!(read_probe(&checked,&foreign,0),Ok(ReadProbe::Branch{left:1,right:2}));
    assert_eq!(read_probe(&checked,&source,usize::MAX),Err(Error::new(ErrorCode::InternalInvariantViolation)));
    assert_eq!(ledger.snapshot(),before);
    assert_eq!(checked.packed_for(&source).unwrap(),words);
    assert_eq!(checked.packed_for(&source).unwrap().as_ptr(),original_ptr);
    assert_eq!(before.used,before.exit+48);assert_eq!(before.pending,0);
    drop(checked);
    assert_eq!(ledger.snapshot().used,before.exit);assert_eq!(ledger.snapshot().pending,0);
    ledger.seal().unwrap();
}

#[test]
fn cancelled_original_check_returns_for_cleanup_and_never_starts_read() {
    let keys=[23,23];let words=[1,0,1,2,0,0];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();let ledger=driver::ledger::<Kind>(&keys,&words);
    let candidate=driver::frozen(&ledger,&words);let work=driver::scratch(&ledger,keys.len());
    let state=CancellationState::new();state.request_cancel();
    let (error,returned)=match check_source_tree(&source,candidate,work,state.token()) {
        Err(pair)=>pair,Ok(_)=>panic!("同一已取消调用不得产生可读Checked"),
    };
    assert_eq!(error,Error::new(ErrorCode::Cancelled));assert_eq!(returned.as_slice(),words);
    assert_eq!(ledger.snapshot().used,ledger.snapshot().exit+48);
    // 取消后的原调用只清理，不以空token重新检查/继续读取。
    drop(returned);ledger.seal().unwrap();
}
