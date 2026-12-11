//! 计量宿主之外的测试准备、独立树形与资源断言辅助。
use cosmos_foundation::{CancellationToken, ErrorCode};
use cosmos_graph_checker::source_tree_checker_control_cost;
use cosmos_memory::{BufferLayout, Building, Frozen, bitmap_storage_bytes};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, resource_entry_control_cost};
use super::{cost, Kind};

pub fn control() -> u64 {
    cost::parent::<Kind>().unwrap()+source_tree_checker_control_cost::<Kind>().unwrap()
        .max(resource_entry_control_cost::<u64>().unwrap()).max(cost::helper::<Kind>().unwrap())
}
pub fn ledger(keys:&[u64],words:&[u64],scratch:u64) -> ResourceLedger {
    let b=8*(keys.len()+words.len()) as u64;
    let e=control(); let limit=b+e+8*words.len() as u64+scratch;
    ResourceLedger::new(b,e,limit,limit).unwrap()
}
pub fn frozen<'l>(ledger:&'l ResourceLedger,words:&[u64]) -> BudgetedBuffer<'l,u64,Frozen> {
    let mut building=BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(words.len() as u64).unwrap()).unwrap();
    {
        let mut loan=building.loan();
        for &word in words { loan.append(word).unwrap(); }
    }
    building.freeze(words.len()).ok().expect("完整复制后冻结")
}
pub fn scratch(ledger:&ResourceLedger,n:usize) -> BudgetedBuffer<'_,u8,Building> {
    let bits=if n==0 {0} else {3*n-2};
    BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(bitmap_storage_bytes(bits as u64).unwrap() as u64).unwrap()).unwrap()
}
/// 独立梳树：前 n−1 分支各含一叶和下一层，末分支两叶，叶源逆序。
pub fn comb(n:usize) -> std::vec::Vec<u64> {
    assert!(n>=2);
    let nodes=2*n-1;
    let mut words=std::vec![0u64;2*nodes];
    for branch in 0..n-1 {
        words[branch]=(n-1+branch) as u64;
        words[nodes+branch]=if branch==n-2 {(nodes-1) as u64} else {(branch+1) as u64};
    }
    for leaf in 0..n { words[n-1+leaf]=(n-1-leaf) as u64; }
    words
}
pub fn round(keys:&[u64],words:&[u64]) -> cosmos_foundation::Result<()> {
    super::host::checker_round_trip::<Kind>(keys,words,0,CancellationToken::empty()).unwrap().0
}
pub fn rejected(keys:&[u64],words:&[u64]) {
    assert_eq!(round(keys,words).unwrap_err().code,ErrorCode::CandidateRejected);
}
