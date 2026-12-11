//! 受控宿主外的断言、人工候选与账目准备；不计作新增生产入口。
use cosmos_foundation::CancellationToken;
use cosmos_graph_checker::CheckedSourceTree;
use cosmos_graph_schema::SourceTreeLayout;
use cosmos_index::U64KeySource;
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, LedgerSnapshot, LedgerState};
use super::super::{plan::plan, check::check_frozen, source_tree_build_checked_control_cost};
use super::cost;
pub(super) struct Kind;

pub(super) fn control() -> u64 {
    const P:Option<u64> = cost::parent::<Kind>();
    P.unwrap().checked_add(source_tree_build_checked_control_cost::<Kind>().unwrap()
        .max(cosmos_graph_checker::source_tree_read_control_cost::<Kind>().unwrap())).unwrap()
}
pub(super) fn layouts(n:u64) -> (SourceTreeLayout,BufferLayout<u8>) { plan(n).unwrap() }
pub(super) fn ledger(keys:&[u64], words:&[u64], shortfall:u64) -> ResourceLedger {
    let (layout,x8)=layouts(keys.len() as u64);
    let b=(keys.len()+words.len()) as u64*8;
    let e=control();
    let l=b+e+layout.allocation_layout().allocation_bytes()+x8.allocation_bytes();
    ResourceLedger::new(b,e,l-shortfall,l).unwrap()
}
pub(super) fn frozen<'l>(ledger:&'l ResourceLedger,words:&[u64]) -> BudgetedBuffer<'l,u64,Frozen> {
    let layout=BufferLayout::for_capacity(words.len() as u64).unwrap();
    let mut building=BudgetedBuffer::<u64,Building>::try_allocate(ledger,layout).unwrap();
    {let mut loan=building.loan();for &word in words {loan.append(word).unwrap();}}
    match building.freeze(words.len()) {
        Ok(frozen)=>frozen,
        Err((error,returned))=>{drop(returned);panic!("实际完整候选freeze失败：{error:?}");}
    }
}
pub(super) fn manual_checked<'s,'i,'l>(source:&'s U64KeySource<'i,Kind>,
    ledger:&'l ResourceLedger, words:&[u64], token:CancellationToken<'_>) -> CheckedSourceTree<'s,'i,'l,Kind> {
    let candidate=frozen(ledger,words);
    let (_,x8)=layouts(source.len());
    check_frozen(source,candidate,x8,ledger,token).ok().expect("独立手列候选真实检查通过")
}
pub(super) fn released(snapshot:LedgerSnapshot) {
    assert_eq!(snapshot.state,LedgerState::Open);
    assert_eq!(snapshot.used,snapshot.exit);
    assert_eq!(snapshot.pending,0);
}
pub(super) fn sealed(snapshot:LedgerSnapshot) {
    assert_eq!(snapshot.state,LedgerState::Sealed);
    assert_eq!(snapshot.used,snapshot.exit);
    assert_eq!(snapshot.pending,0);
}
