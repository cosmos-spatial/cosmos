extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken as T, Error, Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S, VertexKind as V, EdgeKind as E, directed_topology_schema_control_cost};
use cosmos_index::{Domain as D, Position as P, PermutationView as M, permutation_read_support_costs};

fn s<X>() -> u128 { size_of::<X>() as u128 }
fn frame(args: &[u128],locals: &[u128],returned: u128) -> u128 {
    args.iter().chain(locals).copied().chain(core::iter::once(returned)).sum()
}

#[test]
fn independent_u128_five_parents_and_read_support() {
    let entry = frame(&[2*s::<&S<'_>>(),s::<&M<'_,'_,'_,'_,V>>(),s::<&M<'_,'_,'_,'_,E>>(),s::<T<'_>>()],
        &[2*s::<&D<V>>(),2*s::<&D<E>>(),2*s::<u64>(),s::<&mut u64>(),s::<R<()>>(),s::<R<bool>>(),s::<bool>(),s::<Error>()],s::<R<()>>());
    let step = frame(&[2*s::<&S<'_>>(),s::<&M<'_,'_,'_,'_,V>>(),s::<&M<'_,'_,'_,'_,E>>(),s::<T<'_>>(),s::<&mut u64>(),s::<u64>()],
        &[4*s::<u64>(),4*s::<bool>(),s::<R<()>>(),s::<Error>()],s::<R<bool>>());
    let edge = frame(&[2*s::<&S<'_>>(),s::<&M<'_,'_,'_,'_,V>>(),s::<&M<'_,'_,'_,'_,E>>(),s::<u64>()],
        &[s::<&D<E>>(),s::<&D<V>>(),2*s::<R<P<'_,E>>>(),2*s::<P<'_,E>>(),6*s::<R<P<'_,V>>>(),6*s::<P<'_,V>>(),2*s::<R<()>>(),s::<Error>()],s::<R<()>>());
    let compare = frame(&[s::<&D<V>>(),2*s::<P<'_,V>>()],
        &[2*s::<R<u64>>(),2*s::<u64>(),s::<bool>(),s::<Error>()],s::<R<()>>());
    let query = frame(&[],&[2*s::<Error>(),s::<R<u64>>(),4*s::<u64>(),s::<Option<u64>>(),s::<bool>()],s::<R<u64>>());
    let expected = [entry,step,edge,compare,query];
    let actual = [super::frames::entry(),super::frames::step(),super::frames::edge(),super::frames::compare(),super::frames::query()];
    assert_eq!(actual.map(|v|u128::from(v.unwrap())),expected);
    let total: u128 = expected.iter().sum();
    assert_eq!(u128::from(super::parent::compute().unwrap()),total);
    let v = permutation_read_support_costs::<V>().unwrap();
    let e = permutation_read_support_costs::<E>().unwrap();
    let mappings = [v.check_domains,v.to_new,e.check_domains,e.to_new].into_iter().max().unwrap();
    assert_eq!(super::support::quote(),Some(mappings));
    let g = directed_topology_schema_control_cost().unwrap();
    let expected_cost = total + u128::from(g.max(mappings));
    assert_eq!(u128::from(super::directed_endpoint_renumbering_control_cost().unwrap()),expected_cost);
    std::println!("09B五父={expected:?}; A={total}; G={g}; M={mappings}; Cendpoint={expected_cost}");
}

#[test]
fn strict_unknown_zero_times_unknown_and_overflows() {
    use super::arithmetic::{sum,maximum};
    assert_eq!(sum(&[(0,None)]),None);
    assert_eq!(sum(&[(0,Some(u64::MAX)),(1,Some(7))]),Some(7));
    assert_eq!(sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
    assert_eq!(maximum(&[Some(u64::MAX),None,Some(1)]),None);
    let v = permutation_read_support_costs::<V>();
    let e = permutation_read_support_costs::<E>();
    assert_eq!(super::support::compute(v,None),None);
    assert_eq!(super::support::compute(None,e),None);
}
