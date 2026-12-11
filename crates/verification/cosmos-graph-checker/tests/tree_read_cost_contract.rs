mod read_support;
use core::mem::size_of;
use cosmos_foundation::{Error,Result as R};
use cosmos_graph_checker::{CheckedSourceTree as C,SourceTreeNodePosition as P,SourceTreeNodeKind as J,source_tree_read_control_cost};
use cosmos_index::{Position as SP,U64KeySource as Src};
use read_support::{cost,Kind,ReadProbe};
type CK=C<'static,'static,'static,Kind>;type S=Src<'static,Kind>;
type Pos=P<'static,'static,'static,'static,Kind>;type Node=J<'static,'static,'static,'static,Kind>;
fn s<T>()->u128{size_of::<T>() as u128}

#[test]
fn independent_full_probe_parameters_match_slots_and_read_cost() {
    let h=s::<&CK>()+s::<&S>()+s::<usize>()+s::<R<Pos>>()+s::<Pos>()+s::<R<Node>>()+s::<Node>()
        +s::<SP<'static,Kind>>()+2*s::<Pos>()+s::<R<u64>>()+s::<u64>()+2*s::<usize>()
        +s::<ReadProbe>()+s::<R<ReadProbe>>()+s::<Error>();
    assert_eq!(cost::h_probe::<Kind>().unwrap() as u128,h);
    let c=source_tree_read_control_cost::<Kind>().unwrap();let e=cost::control::<Kind>().unwrap();
    assert_eq!(e as u128,h+c as u128);
    println!("Hprobe={h} C07D={c} E_probe={e}");
    const TERMS:[(u64,Option<u64>);13]=cost::terms::<Kind>();
    for i in 0..TERMS.len(){let mut changed=TERMS;changed[i].1=None;assert_eq!(cost::sum(&changed),None);}
    assert_eq!(cost::sum(&[(0,None)]),None);assert_eq!(cost::sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(cost::sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
}
