extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationState as CS,CancellationToken as T,Error,Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,directed_topology_schema_control_cost};
use cosmos_index::{Domain as D,PermutationView as M,permutation_control_cost,u64_schema_support_costs,u8_bitmap_check_support_costs};
use cosmos_memory::{BufferLayout as X,Building,LoanBuffer as L,loan_control_costs};
use cosmos_runtime::{BudgetedBuffer as W,ResourceLedger as Ledger,LedgerSnapshot as Snapshot,two_buffer_control_cost,resource_entry_control_cost};
use super::{host::{Plan,Outcome},host_cost};
fn s<A>()->u128{size_of::<A>() as u128}
fn peak(xs:&[u128])->u128{*xs.iter().max().unwrap()}
#[test] fn independent_u128_thirteen_frames_k_qtoken_b_d_e_and_every_parent_q(){
 let outer=4*s::<&[u64]>()+s::<&CS>()+13*s::<u64>()+s::<T<'_>>()+s::<usize>()+s::<Option<u64>>()+s::<R<u64>>()+2*s::<Error>()+s::<R<Plan>>()+s::<Plan>()+2*s::<X<u64>>()+s::<X<u8>>()+s::<R<Ledger>>()+s::<Ledger>()+s::<&Ledger>()+2*s::<R<()>>()+2*s::<R<Outcome>>();
 let borrowed=4*s::<&[u64]>()+2*s::<u64>()+s::<Option<u64>>()+2*s::<R<u64>>()+2*s::<Error>();
 let column=s::<&[u64]>()+2*s::<usize>()+2*s::<u64>()+s::<Option<u64>>()+2*s::<R<u64>>()+2*s::<Error>();
 let plan=4*s::<u64>()+s::<bool>()+s::<R<X<u64>>>()+2*s::<X<u64>>()+s::<R<X<u8>>>()+s::<X<u8>>()+s::<R<usize>>()+s::<usize>()+s::<Option<u64>>()+s::<R<u64>>()+s::<Plan>()+s::<R<Plan>>()+2*s::<Error>();
 let query=2*s::<Error>()+2*s::<R<u64>>()+3*s::<u64>()+s::<bool>()+s::<Option<u64>>();
 let run=s::<u64>()+4*s::<&[u64]>()+2*s::<X<u64>>()+s::<X<u8>>()+s::<&Ledger>()+s::<T<'_>>()+s::<R<S<'_>>>()+s::<S<'_>>()+s::<&S<'_>>()+s::<R<W<'_,u64,Building>>>()+4*s::<W<'_,u64,Building>>()+s::<R<W<'_,u8,Building>>>()+s::<W<'_,u8,Building>>()+2*s::<R<()>>()+s::<Error>();
 let construct=2*s::<&S<'_>>()+4*s::<&[u64]>()+4*s::<&mut W<'_,u64,Building>>()+s::<&mut W<'_,u8,Building>>()+s::<T<'_>>()+2*s::<L<'_,u64>>()+s::<&D<V>>()+s::<u64>()+s::<R<S<'_>>>()+s::<S<'_>>()+3*s::<R<()>>()+s::<Error>();
 let map_slots=2*s::<L<'_,u64>>()+2*s::<L<'_,u8>>()+s::<R<M<'_,'_,'_,'_,V>>>()+s::<M<'_,'_,'_,'_,V>>()+s::<R<M<'_,'_,'_,'_,E>>>()+s::<M<'_,'_,'_,'_,E>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+2*s::<R<()>>()+s::<Error>();
 let generate=s::<&S<'_>>()+2*s::<&[u64]>()+2*s::<&mut W<'_,u64,Building>>()+s::<&mut W<'_,u8,Building>>()+2*s::<&mut L<'_,u64>>()+s::<T<'_>>()+2*s::<&D<V>>()+2*s::<&D<E>>()+2*s::<u64>()+s::<D<V>>()+s::<D<E>>()+map_slots;
 let final_check=2*s::<&S<'_>>()+2*s::<&[u64]>()+2*s::<&mut W<'_,u64,Building>>()+s::<&mut W<'_,u8,Building>>()+s::<T<'_>>()+2*s::<&D<V>>()+2*s::<&D<E>>()+map_slots;
 let finish=4*s::<R<()>>()+s::<&Ledger>()+s::<T<'_>>()+3*s::<Error>()+s::<Snapshot>()+s::<Outcome>()+s::<R<Outcome>>();
 let drop64=s::<W<'_,u64,Building>>()+s::<()>();let drop8=s::<W<'_,u8,Building>>()+s::<()>();let observe=s::<T<'_>>()+s::<bool>()+s::<Error>()+s::<R<()>>();
 let expected=[outer,borrowed,column,plan,query,run,construct,generate,final_check,finish,drop64,drop8,observe];
 assert_eq!(host_cost::frames().map(|v|u128::from(v.unwrap())),expected);let parent:u128=expected.iter().sum();assert_eq!(u128::from(host_cost::parent().unwrap()),parent);
 let qt=s::<&CS>()+s::<Option<&CS>>()+s::<T<'_>>();assert_eq!(u128::from(host_cost::q_token().unwrap()),qt);
 let schema=u64_schema_support_costs::<V,E>().unwrap();let bitmap=u8_bitmap_check_support_costs().unwrap();let loan=loan_control_costs::<u64>().unwrap();
 let k=peak(&[schema.two_buffer_cost_query.into(),bitmap.bytes.into(),bitmap.layout.into(),bitmap.two_buffer_cost_query.into(),loan.slice.into(),qt]);assert_eq!(u128::from(host_cost::k().unwrap()),k);
 let c=u128::from(cosmos_graph_producer::directed_renumbered_endpoints_producer_control_cost().unwrap());let c9=u128::from(cosmos_graph_checker::directed_endpoint_renumbering_control_cost().unwrap());let g=u128::from(directed_topology_schema_control_cost().unwrap());
 let pv=u128::from(permutation_control_cost::<V>().unwrap());let pe=u128::from(permutation_control_cost::<E>().unwrap());let e64=u128::from(two_buffer_control_cost::<u64>().unwrap());let e8=u128::from(two_buffer_control_cost::<u8>().unwrap());let j64=u128::from(resource_entry_control_cost::<u64>().unwrap());let j8=u128::from(resource_entry_control_cost::<u8>().unwrap());
 let exit=u128::from(host_cost::host_control_cost().unwrap());assert_eq!(exit,parent+peak(&[c,c9,pv,pe,e64,e8,j64,j8,k]));
 let qo=observe+g;let qc=column+g;let qb=borrowed+peak(&[qc,g]);let qp=plan+peak(&[g,bitmap.bytes.into(),bitmap.layout.into()]);
 let qq=query+peak(&[c,c9,pv,pe,schema.two_buffer_cost_query.into(),bitmap.two_buffer_cost_query.into(),j64,j8,g]);
 let qd64=drop64+e64;let qd8=drop8+e8;let qgen=generate+peak(&[g,j64,j8,pv,pe,c]);let qfinal=final_check+peak(&[g,j64,j8,pv,pe,c9]);
 let qconstruct=construct+peak(&[j64,loan.slice.into(),g,qgen,qfinal]);let qrun=run+peak(&[g,e64,e8,qconstruct,qd64,qd8]);let qfinish=finish+peak(&[j64,j8,qo]);let qouter=outer+peak(&[qt,qo,qb,qp,qq,g,bitmap.layout.into(),j64,j8,qrun,qfinish]);
 let qs=[qouter,qb,qc,qp,qq,qrun,qconstruct,qgen,qfinal,qfinish,qd64,qd8,qo];for q in qs{assert!(q<=exit);}
 let(v,e,b)=super::host::workspace_plan(4,4).unwrap();let dv=v.allocation_bytes();let de=e.allocation_bytes();let db=b.allocation_bytes();assert_eq!((dv,de,db),(32,32,1));let d=u128::from(dv)+3*u128::from(de)+u128::from(db);assert_eq!(d,129);
 let os=[0,1,0,2];let ot=[1,1,1,0];let p=[2,0,3,1];let ep=[1,3,0,2];let actual_b=super::host::borrowed_bytes(&os,&ot,&p,&ep).unwrap();assert_eq!(u128::from(actual_b),16*s::<u64>()+s::<CS>());
 // 多余尾部即使随后被拒绝也完整计 B。
 let long=[1,2,3,4,5];assert_eq!(super::host::borrowed_bytes(&os,&ot,&long,&ep).unwrap(),actual_b+8);
 std::println!("09F宿主H={expected:?}; Ahost={parent}; Qtoken={qt}; K={k}; E={exit}; Q={qs:?}; B={actual_b}; dv={dv}; de={de}; db={db}; D={d}");
}
#[test] fn strict_unknown_and_non_dominant_unknown_zero_mul_add_overflow_layout(){
 use super::arithmetic::{sum,maximum};assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(maximum(&[Some(u64::MAX),None]),None);assert!(super::host::workspace_plan(u64::MAX,0).is_err());
}
