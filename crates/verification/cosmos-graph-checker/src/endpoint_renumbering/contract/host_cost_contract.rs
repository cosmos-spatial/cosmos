extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationState as CS, CancellationToken as T, Error, Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S, VertexKind as V, EdgeKind as E, directed_topology_schema_control_cost};
use cosmos_index::{Domain as D, PermutationView as M, permutation_control_cost, u64_schema_support_costs, u8_bitmap_check_support_costs};
use cosmos_memory::{BufferLayout as X, Building, LoanBuffer as Loan};
use cosmos_runtime::{BudgetedBuffer as W, ResourceLedger as Ledger, LedgerSnapshot as Snapshot, two_buffer_control_cost, resource_entry_control_cost};
use super::{host::{Plan,Outcome},host_cost};

fn s<A>() -> u128 { size_of::<A>() as u128 }
fn frame(args: &[u128],locals: &[u128],ret: u128) -> u128 {
    args.iter().chain(locals).copied().chain(core::iter::once(ret)).sum()
}

#[test]
fn independent_u128_ten_host_parents_token_k_and_full_e() {
    let outer=frame(&[6*s::<&[u64]>(),s::<&CS>(),3*s::<u64>()],
        &[11*s::<u64>(),s::<T<'_>>(),s::<usize>(),s::<Option<u64>>(),s::<R<u64>>(),2*s::<Error>(),s::<R<Plan>>(),s::<Plan>(),
          2*s::<X<u64>>(),s::<X<u8>>(),s::<R<Ledger>>(),s::<Ledger>(),s::<&Ledger>(),2*s::<R<()>>(),s::<R<Outcome>>()],s::<R<Outcome>>());
    let borrowed=frame(&[6*s::<&[u64]>()],&[2*s::<u64>(),s::<Option<u64>>(),s::<R<u64>>(),2*s::<Error>()],s::<R<u64>>());
    let column=frame(&[s::<&[u64]>()],&[2*s::<usize>(),2*s::<u64>(),s::<Option<u64>>(),s::<R<u64>>(),2*s::<Error>()],s::<R<u64>>());
    let plan=frame(&[2*s::<u64>()],&[2*s::<u64>(),s::<bool>(),s::<R<X<u64>>>(),2*s::<X<u64>>(),s::<R<X<u8>>>(),s::<X<u8>>(),
        s::<R<usize>>(),s::<usize>(),s::<Option<u64>>(),s::<R<u64>>(),s::<Plan>(),2*s::<Error>()],s::<R<Plan>>());
    let control=frame(&[],&[2*s::<Error>(),s::<R<u64>>(),3*s::<u64>(),s::<bool>(),s::<Option<u64>>()],s::<R<u64>>());
    let run=frame(&[2*s::<u64>(),6*s::<&[u64]>(),2*s::<X<u64>>(),s::<X<u8>>(),s::<&Ledger>(),s::<T<'_>>()],
        &[2*s::<R<S<'_>>>(),2*s::<S<'_>>(),2*s::<&S<'_>>(),s::<R<W<'_,u64,Building>>>(),2*s::<W<'_,u64,Building>>(),
        s::<R<W<'_,u8,Building>>>(),s::<W<'_,u8,Building>>(),s::<R<()>>(),s::<Error>()],s::<R<()>>());
    let maps=frame(&[2*s::<&S<'_>>(),2*s::<&[u64]>(),2*s::<&mut W<'_,u64,Building>>(),s::<&mut W<'_,u8,Building>>(),s::<T<'_>>()],
        &[2*s::<&D<V>>(),2*s::<&D<E>>(),2*s::<Loan<'_,u64>>(),2*s::<Loan<'_,u8>>(),s::<R<M<'_,'_,'_,'_,V>>>(),s::<M<'_,'_,'_,'_,V>>(),
        s::<R<M<'_,'_,'_,'_,E>>>(),s::<M<'_,'_,'_,'_,E>>(),s::<&M<'_,'_,'_,'_,V>>(),s::<&M<'_,'_,'_,'_,E>>(),s::<R<()>>(),s::<Error>()],s::<R<()>>());
    let finish=frame(&[s::<R<()>>(),s::<&Ledger>(),s::<T<'_>>()],
        &[3*s::<R<()>>(),3*s::<Error>(),s::<Snapshot>(),s::<Outcome>()],s::<R<Outcome>>());
    let drop64=frame(&[s::<W<'_,u64,Building>>()],&[],s::<()>());
    let drop8=frame(&[s::<W<'_,u8,Building>>()],&[],s::<()>());
    let expected=[outer,borrowed,column,plan,control,run,maps,finish,drop64,drop8];
    assert_eq!(host_cost::frames().map(|v|u128::from(v.unwrap())),expected);
    let total: u128=expected.iter().sum();
    assert_eq!(u128::from(host_cost::parent().unwrap()),total);
    let token=s::<&CS>()+s::<Option<&CS>>()+s::<T<'_>>();
    assert_eq!(u128::from(host_cost::q_token().unwrap()),token);
    let schema=u64_schema_support_costs::<V,E>().unwrap();
    let bitmap=u8_bitmap_check_support_costs().unwrap();
    let k=[schema.two_buffer_cost_query,bitmap.bytes,bitmap.layout,bitmap.two_buffer_cost_query].into_iter().max().unwrap();
    assert_eq!(host_cost::k(),Some(k));
    let child=[directed_topology_schema_control_cost().unwrap(),two_buffer_control_cost::<u64>().unwrap(),two_buffer_control_cost::<u8>().unwrap(),
        resource_entry_control_cost::<u64>().unwrap(),resource_entry_control_cost::<u8>().unwrap(),super::super::directed_endpoint_renumbering_control_cost().unwrap(),
        permutation_control_cost::<V>().unwrap(),permutation_control_cost::<E>().unwrap(),k,token as u64].into_iter().max().unwrap();
    let e=host_cost::host_control_cost().unwrap();
    assert_eq!(u128::from(e),total+u128::from(child));
    std::println!("09B十宿主父={expected:?}; Ahost={total}; Qtoken={token}; K={k}; child={child}; E={e}");
}
