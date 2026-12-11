//! 仅cfg(test)的必要故障接缝；不成为生产Checked签发路径。
extern crate std;
use cosmos_foundation::{Error,ErrorCode};
use cosmos_index::U64KeySource;
use cosmos_memory::{BufferLayout,Frozen};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,resource_entry_control_cost};
use super::{CheckedSourceTree,SourceTreeNodePosition};
struct Kind;

fn ledger(keys:&[u64],words:&[u64])->ResourceLedger {
    let b=8*(keys.len()+words.len()) as u64;
    let e=crate::source_tree_checker_control_cost::<Kind>().unwrap()
        +resource_entry_control_cost::<u64>().unwrap()+crate::source_tree_read_control_cost::<Kind>().unwrap();
    let l=b+e+8*words.len() as u64;ResourceLedger::new(b,e,l,l).unwrap()
}
fn frozen<'l>(ledger:&'l ResourceLedger,words:&[u64])->BudgetedBuffer<'l,u64,Frozen> {
    let mut owner=BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(words.len() as u64).unwrap()).unwrap();
    {let mut loan=owner.loan();for &word in words{loan.append(word).unwrap();}}
    owner.freeze(words.len()).ok().expect("真实初始化并freeze")
}
// 私有接缝只为破坏已检内部不变量；所有正常外部用例必须经真实07C。
fn forged<'s,'i,'l>(source:&'s U64KeySource<'i,Kind>,ledger:&'l ResourceLedger,words:&[u64])->CheckedSourceTree<'s,'i,'l,Kind> {
    CheckedSourceTree{source,candidate:frozen(ledger,words)}
}

#[test]
fn private_short_long_shape_and_invalid_local_position_are_iiv() {
    let keys=[1,2];let source=U64KeySource::<Kind>::new(&keys).unwrap();
    for words in [&[1,0,1,2,0][..],&[1,0,1,2,0,0,0][..]] {
        let ledger=ledger(&keys,words);let checked=forged(&source,&ledger,words);
        assert_eq!(checked.node_count(),Err(Error::new(ErrorCode::InternalInvariantViolation)));
        assert_eq!(checked.node_position(0).err().unwrap().code,ErrorCode::InternalInvariantViolation);
        let position=SourceTreeNodePosition{tree:&checked,index:0};
        assert_eq!(checked.read_node(position).err().unwrap().code,ErrorCode::InternalInvariantViolation);
        drop(checked);ledger.seal().unwrap();
    }
    let words=[1,0,1,2,0,0];let ledger=ledger(&keys,&words);let checked=forged(&source,&ledger,&words);
    let position=SourceTreeNodePosition{tree:&checked,index:usize::MAX};
    assert_eq!(checked.read_node(position).err().unwrap().code,ErrorCode::InternalInvariantViolation);
    drop(checked);ledger.seal().unwrap();
}

#[test]
fn private_child_degeneracy_and_leaf_source_range_are_iiv() {
    let keys=[1,2];let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let cases=[([1,0,1,1,0,0],0),([0,0,1,2,0,0],0),([3,0,1,2,0,0],0),
        ([1,0,1,3,0,0],0),([1,2,1,2,1,0],1),([1,1,1,2,2,0],1),([1,2,1,2,0,0],1)];
    for (words,node) in cases {
        let ledger=ledger(&keys,&words);let checked=forged(&source,&ledger,&words);let before=ledger.snapshot();
        let position=SourceTreeNodePosition{tree:&checked,index:node};
        assert_eq!(checked.read_node(position).err().unwrap(),Error::new(ErrorCode::InternalInvariantViolation));
        assert_eq!(ledger.snapshot(),before);assert_eq!(checked.candidate.as_slice(),words);
        drop(checked);ledger.seal().unwrap();
    }
}

#[test]
fn foreign_actual_tree_identity_precedes_bad_shape_and_invalid_position() {
    let keys=[1,2];let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let good=[1,0,1,2,0,0];let bad=[1,0,1,2,0];
    let a=ledger(&keys,&good);let b=ledger(&keys,&bad);
    let first=forged(&source,&a,&good);let second=forged(&source,&b,&bad);
    let position=SourceTreeNodePosition{tree:&first,index:usize::MAX};
    assert_eq!(second.read_node(position).err().unwrap(),Error::new(ErrorCode::ContractMismatch));
    drop(first);drop(second);a.seal().unwrap();b.seal().unwrap();
}
