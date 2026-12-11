mod tree_support;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken as T, Error, Result as R};
use cosmos_graph_schema::SourceTreeLayout as L;
use cosmos_graph_checker::{CheckedSourceTree as Ck,source_tree_checker_control_cost};
use cosmos_index::{U64KeySource as Src,u64_schema_support_costs};
use cosmos_memory::{BufferLayout,Building,Frozen,LoanBuffer};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerSnapshot,resource_entry_control_cost};
use tree_support::{cost,copy_cost,Kind};
type B=BudgetedBuffer<'static,u64,Building>;
type F=BudgetedBuffer<'static,u64,Frozen>;
type B8=BudgetedBuffer<'static,u8,Building>;
type CK=Ck<'static,'static,'static,Kind>;
type S=Src<'static,Kind>;
type X64=BufferLayout<u64>;type X8=BufferLayout<u8>;
type FR=core::result::Result<F,(Error,B)>;type CR=core::result::Result<CK,(Error,F)>;
fn s<X>()->u128{size_of::<X>() as u128}

#[test]
fn independent_new_host_frames_and_shared_copy_frames_u128() {
    let outer=2*s::<&[u64]>()+s::<u64>()+s::<T<'_>>()+s::<R<()>>()+s::<Error>()+5*s::<usize>()
        +s::<Option<u64>>()+s::<R<u64>>()+21*s::<u64>()+2*s::<bool>()+s::<R<L>>()+s::<L>()+s::<R<X64>>()+s::<X64>()
        +s::<R<usize>>()+s::<R<X8>>()+s::<X8>()+s::<&X64>()+s::<&X8>()+s::<R<ResourceLedger>>()+s::<ResourceLedger>()
        +s::<&ResourceLedger>()+2*s::<R<()>>()+s::<LedgerSnapshot>()+s::<cost::Outcome>()+s::<R<cost::Outcome>>()+s::<Error>();
    let run=2*s::<&[u64]>()+s::<X64>()+s::<X8>()+s::<&ResourceLedger>()+s::<T<'_>>()+s::<R<()>>()+s::<R<S>>()+s::<S>()
        +s::<R<B>>()+s::<B>()+s::<&mut B>()+s::<LoanBuffer<'_,u64>>()+s::<&mut LoanBuffer<'_,u64>>()+s::<R<()>>()+s::<usize>()
        +s::<FR>()+2*s::<F>()+s::<(Error,B)>()+s::<Error>()+s::<B>()+s::<R<B8>>()+s::<B8>()+s::<&S>()+s::<CR>()+2*s::<CK>()
        +s::<(Error,F)>()+s::<Error>()+s::<F>()+s::<&CK>()+s::<R<&[u64]>>()+s::<&[u64]>()+s::<usize>()+2*s::<bool>()
        +s::<R<u64>>()+2*s::<u64>()+s::<R<()>>()+s::<Error>();
    let copy=s::<&[u64]>()+s::<&mut LoanBuffer<'_,u64>>()+s::<T<'_>>()+s::<usize>()+s::<&mut usize>()+s::<&mut LoanBuffer<'_,u64>>()+s::<R<bool>>()+s::<bool>()+s::<Error>()+s::<R<()>>();
    let step=s::<&[u64]>()+s::<&mut LoanBuffer<'_,u64>>()+s::<&mut usize>()+s::<T<'_>>()+2*s::<R<()>>()+5*s::<usize>()+4*s::<bool>()+s::<R<u64>>()+s::<u64>()+s::<&mut LoanBuffer<'_,u64>>()+s::<Error>()+s::<R<bool>>();
    let read=s::<&[u64]>()+s::<usize>()+s::<Option<&u64>>()+s::<u64>()+s::<Error>()+s::<R<u64>>();
    let observe=s::<T<'_>>()+s::<bool>()+s::<Error>()+s::<R<()>>();let drop=s::<B>()+s::<()>();
    for (a,e) in [(cost::h_outer(),outer),(cost::h_run::<Kind>(),run),(copy_cost::h_copy(),copy),
        (copy_cost::h_copy_step(),step),(copy_cost::h_read(),read),(copy_cost::h_observe(),observe),(copy_cost::h_drop_building(),drop)] {assert_eq!(a.unwrap() as u128,e);}
    let parent=outer+run+copy+step+read+observe+drop;assert_eq!(cost::parent::<Kind>().unwrap() as u128,parent);
    const SC:Option<cosmos_index::U64SchemaSupportCosts>=u64_schema_support_costs::<Kind,Kind>();let sc=SC.unwrap();
    let k=sc.scalar.max(sc.layout).max(sc.loan);assert_eq!(cost::helper::<Kind>().unwrap(),k);
    let c=source_tree_checker_control_cost::<Kind>().unwrap();let entry=resource_entry_control_cost::<u64>().unwrap();
    assert_eq!(tree_support::driver::control() as u128,parent+c.max(entry).max(k) as u128);
    std::println!("HOST Houter={outer} Hrun={run} Hcopy={copy} Hstep={step} Hread={read} Hobserve={observe} Hdrop={drop} A={parent} K={k} C07C={c} entry64={entry} E={}",tree_support::driver::control());
    let original=cost::parent_terms::<Kind>();for i in 0..original.len(){let mut changed=original;changed[i].1=None;assert_eq!(cost::sum(&changed),None);}
    assert_eq!(cost::sum(&[(0,None)]),None);assert_eq!(cost::sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(cost::sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(cost::maximum(&[Some(u64::MAX),None]),None);
}
