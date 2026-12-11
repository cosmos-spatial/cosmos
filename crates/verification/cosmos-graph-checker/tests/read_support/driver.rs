//! 受控读取宿主之外的真实准备；不声明完整Producer/Checker/读取组合资源合同。
use cosmos_foundation::CancellationToken;
use cosmos_graph_checker::{CheckedSourceTree, check_source_tree, source_tree_checker_control_cost};
use cosmos_index::U64KeySource;
use cosmos_memory::{BufferLayout, Building, Frozen, bitmap_storage_bytes};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, resource_entry_control_cost};
use super::cost;

pub fn ledger<K>(keys:&[u64],words:&[u64]) -> ResourceLedger {
    let b=8*(keys.len()+words.len()) as u64;
    let bits=if keys.is_empty(){0}else{3*keys.len()-2};
    let d8=bitmap_storage_bytes(bits as u64).unwrap() as u64;
    // 测试驱动保守保留实际旧库调用控制与具名读取E，非未知费用填零。
    let e=source_tree_checker_control_cost::<K>().unwrap()+resource_entry_control_cost::<u64>().unwrap()+cost::control::<K>().unwrap();
    let l=b+e+8*words.len() as u64+d8;
    ResourceLedger::new(b,e,l,l).unwrap()
}
pub fn frozen<'l>(ledger:&'l ResourceLedger,words:&[u64]) -> BudgetedBuffer<'l,u64,Frozen> {
    let mut building=BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(words.len() as u64).unwrap()).unwrap();
    {let mut loan=building.loan();for &word in words {loan.append(word).unwrap();}}
    building.freeze(words.len()).ok().expect("完整实际初始化后freeze")
}
pub fn scratch<'l>(ledger:&'l ResourceLedger,n:usize) -> BudgetedBuffer<'l,u8,Building> {
    let bits=if n==0{0}else{3*n-2};
    BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(bitmap_storage_bytes(bits as u64).unwrap() as u64).unwrap()).unwrap()
}
pub fn checked<'s,'i,'l,K>(source:&'s U64KeySource<'i,K>,ledger:&'l ResourceLedger,words:&[u64]) -> CheckedSourceTree<'s,'i,'l,K> {
    let candidate=frozen(ledger,words);
    let work=scratch(ledger,source.len() as usize);
    match check_source_tree(source,candidate,work,CancellationToken::empty()) {
        Ok(checked)=>checked,
        Err((error,returned))=>{drop(returned);panic!("真实07C准备失败：{error:?}");}
    }
}
