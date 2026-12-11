//! 独立u128逐参数/局部/返回，十二父、全部Q和B/D/E，不从生产帧生成期望。
extern crate std;
use cosmos_foundation::{CancellationState as CS,CancellationToken as T,Error,Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,OriginalSourceKind as O,VertexOriginsView as OV,EdgeOriginsView as OE};
use cosmos_index::{Domain as D,PermutationView as M,permutation_control_cost,u64_schema_support_costs,u8_bitmap_check_support_costs};
use cosmos_memory::{BufferLayout as X,Building,LoanBuffer as L,loan_control_costs};
use cosmos_runtime::{BudgetedBuffer as W,ResourceLedger as Ledger,LedgerSnapshot as Snapshot,two_buffer_control_cost,resource_entry_control_cost};
use cosmos_graph_producer::directed_origins_producer_control_cost;
use cosmos_graph_checker::directed_origins_renumbering_control_cost;
use super::host::{Plan,Outcome};
fn s<A>()->u128{core::mem::size_of::<A>()as u128}
#[test]fn origins_independent_u128_twelve_hosts_all_q_complete_k_b_d_e(){
 let outer=10*s::<&[u64]>()+s::<&CS>()+20*s::<u64>()+s::<T<'_>>()+s::<usize>()+s::<Option<u64>>()+s::<R<u64>>()+2*s::<Error>()+s::<R<Plan>>()+s::<Plan>()+6*s::<X<u64>>()+s::<X<u8>>()+s::<R<Ledger>>()+s::<Ledger>()+s::<&Ledger>()+2*s::<R<()>>()+2*s::<R<Outcome>>();
 let borrowed=10*s::<&[u64]>()+2*s::<u64>()+s::<Option<u64>>()+2*s::<R<u64>>()+2*s::<Error>();
 let column=s::<&[u64]>()+2*s::<usize>()+2*s::<u64>()+s::<Option<u64>>()+2*s::<R<u64>>()+2*s::<Error>();
 let plan=8*s::<u64>()+s::<bool>()+s::<R<X<u64>>>()+6*s::<X<u64>>()+s::<R<X<u8>>>()+s::<X<u8>>()+s::<R<usize>>()+s::<usize>()+s::<Option<u64>>()+s::<R<u64>>()+s::<Plan>()+s::<R<Plan>>()+2*s::<Error>();
 let query=2*s::<Error>()+2*s::<R<u64>>()+3*s::<u64>()+s::<bool>()+s::<Option<u64>>();
 let run=3*s::<u64>()+10*s::<&[u64]>()+6*s::<X<u64>>()+s::<X<u8>>()+s::<&Ledger>()+s::<T<'_>>()+2*s::<R<S<'_>>>()+2*s::<S<'_>>()+2*s::<&S<'_>>()+s::<D<O>>()+s::<&D<O>>()+s::<R<OV<'_,'_,'_,'_>>>()+s::<OV<'_,'_,'_,'_>>()+s::<R<OE<'_,'_,'_,'_>>>()+s::<OE<'_,'_,'_,'_>>()+s::<&OV<'_,'_,'_,'_>>()+s::<&OE<'_,'_,'_,'_>>()+s::<R<W<'_,u64,Building>>>()+6*s::<W<'_,u64,Building>>()+s::<R<W<'_,u8,Building>>>()+s::<W<'_,u8,Building>>()+2*s::<R<()>>()+s::<Error>();
 let maps=2*s::<&S<'_>>()+2*s::<&[u64]>()+s::<&D<O>>()+s::<&OV<'_,'_,'_,'_>>()+s::<&OE<'_,'_,'_,'_>>()+6*s::<&mut W<'_,u64,Building>>()+s::<&mut W<'_,u8,Building>>()+s::<T<'_>>()+2*s::<&D<V>>()+2*s::<&D<E>>()+2*s::<L<'_,u64>>()+2*s::<L<'_,u8>>()+s::<R<M<'_,'_,'_,'_,V>>>()+s::<M<'_,'_,'_,'_,V>>()+s::<R<M<'_,'_,'_,'_,E>>>()+s::<M<'_,'_,'_,'_,E>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+2*s::<R<()>>()+s::<Error>();
 let origins=2*s::<&S<'_>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+s::<&D<O>>()+2*s::<&OV<'_,'_,'_,'_>>()+2*s::<&OE<'_,'_,'_,'_>>()+4*s::<&mut W<'_,u64,Building>>()+s::<T<'_>>()+4*s::<L<'_,u64>>()+4*s::<&[u64]>()+s::<R<OV<'_,'_,'_,'_>>>()+s::<OV<'_,'_,'_,'_>>()+s::<R<OE<'_,'_,'_,'_>>>()+s::<OE<'_,'_,'_,'_>>()+3*s::<R<()>>()+s::<Error>();
 let finish=4*s::<R<()>>()+s::<&Ledger>()+s::<T<'_>>()+3*s::<Error>()+s::<Snapshot>()+s::<Outcome>()+s::<R<Outcome>>();
 let drop64=s::<W<'_,u64,Building>>()+s::<()>();let drop8=s::<W<'_,u8,Building>>()+s::<()>();let observe=s::<T<'_>>()+s::<bool>()+s::<Error>()+s::<R<()>>();
 let expected=[outer,borrowed,column,plan,query,run,maps,origins,finish,drop64,drop8,observe];assert_eq!(super::host_cost::frames().map(|v|u128::from(v.unwrap())),expected);let parent:u128=expected.iter().sum();assert_eq!(u128::from(super::host_cost::parent().unwrap()),parent);
 let qtoken=s::<&CS>()+s::<Option<&CS>>()+s::<T<'_>>();assert_eq!(u128::from(super::host_cost::q_token().unwrap()),qtoken);
 let schema=u64_schema_support_costs::<V,E>().unwrap();let bitmap=u8_bitmap_check_support_costs().unwrap();let wide=loan_control_costs::<u64>().unwrap();let k=[u128::from(schema.two_buffer_cost_query),u128::from(bitmap.bytes),u128::from(bitmap.layout),u128::from(bitmap.two_buffer_cost_query),u128::from(wide.slice),qtoken].into_iter().max().unwrap();assert_eq!(u128::from(super::host_cost::k().unwrap()),k);
 let cb=u128::from(directed_origins_producer_control_cost().unwrap());let cc=u128::from(directed_origins_renumbering_control_cost().unwrap());let pv=u128::from(permutation_control_cost::<V>().unwrap());let pe=u128::from(permutation_control_cost::<E>().unwrap());let e64=u128::from(two_buffer_control_cost::<u64>().unwrap());let e8=u128::from(two_buffer_control_cost::<u8>().unwrap());let j64=u128::from(resource_entry_control_cost::<u64>().unwrap());let j8=u128::from(resource_entry_control_cost::<u8>().unwrap());let g=u128::from(cosmos_graph_schema::directed_topology_schema_control_cost().unwrap());let cs=u128::from(cosmos_graph_schema::directed_origins_schema_control_cost().unwrap());
 let e=u128::from(super::host_cost::host_control_cost().unwrap());assert_eq!(e,parent+[cb,cc,pv,pe,e64,e8,j64,j8,k].into_iter().max().unwrap());
 let qo=observe+g;let qc=column+g;let qb=borrowed+qc.max(g);let qp=plan+g.max(u128::from(bitmap.bytes)).max(u128::from(bitmap.layout));let qh=query+[cb,cc,pv,pe,u128::from(schema.two_buffer_cost_query),u128::from(bitmap.two_buffer_cost_query),j64,j8,g].into_iter().max().unwrap();let qd64=drop64+e64;let qd8=drop8+e8;
 let qorigins=origins+[j64,u128::from(wide.slice),cb,cs,cc].into_iter().max().unwrap();let qmaps=maps+[g,j64,j8,pv,pe,qorigins].into_iter().max().unwrap();let qrun=run+[g,cs,e64,e8,qmaps,qd64,qd8].into_iter().max().unwrap();let qfinish=finish+j64.max(j8).max(qo);let qouter=outer+[qtoken,qo,qb,qp,qh,g,u128::from(bitmap.layout),j64,j8,qrun,qfinish].into_iter().max().unwrap();for q in[qo,qc,qb,qp,qh,qd64,qd8,qorigins,qmaps,qrun,qfinish,qouter]{assert!(q<=e);}
 let(v,edge,bits,vo,vt,eo,et)=super::host::workspace_plan(4,4,6,5).unwrap();let actual=[v.allocation_bytes(),edge.allocation_bytes(),bits.allocation_bytes(),vo.allocation_bytes(),vt.allocation_bytes(),eo.allocation_bytes(),et.allocation_bytes()];assert_eq!(actual,[32,32,1,40,48,40,40]);let d: u128=actual.into_iter().map(u128::from).sum();assert_eq!(d,233);let b=45*s::<u64>()+s::<CS>();
 std::println!("09D 十二宿主H={expected:?}; Ahost={parent}; Qtoken={qtoken}; K={k}; E={e}; B={b}; D={d}; Qouter={qouter}");
}
#[test]fn origins_host_strict_unknown_zero_unknown_overflow_and_layout_bound(){use super::arithmetic::{sum,maximum};assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(maximum(&[Some(u64::MAX),None]),None);assert!(super::host::workspace_plan(u64::MAX,0,0,0).is_err());assert!(super::host::workspace_plan(0,u64::MAX,0,0).is_err());}
