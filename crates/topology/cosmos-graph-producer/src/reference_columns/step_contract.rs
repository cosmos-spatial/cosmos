extern crate std;
use super::behavior_contract::*;use cosmos_foundation::{CancellationState,CancellationToken as T,ErrorCode as C};use cosmos_graph_schema::{DirectedGraphSource as S,EdgeVertexReferenceView as F,PartialVertexEdgeReferenceView as P};
#[test]fn both_real_steps_256_257_and_same_state_cancel(){
 for count in [256,257]{let src=std::vec![0_u64;count];let dst=std::vec![0_u64;count];let values=std::vec![0_u64;count];let present=std::vec![1_u8;count];let order:std::vec::Vec<u64>=(0..count as u64).collect();let graph=S::new(count as u64,&src,&dst,T::empty()).unwrap();
  with_map(graph.vertex_domain(),graph.vertex_domain(),&order,|v|with_map(graph.edge_domain(),graph.edge_domain(),&order,|e|{
   let f=F::from_source(&graph,&values,T::empty()).unwrap();let p=P::from_source(&graph,&present,&values,T::empty()).unwrap();let state=CancellationState::new();
   let mut a=narrow(count as u64);let mut b=wide(count as u64);let mut c=wide(count as u64);let mut al=a.loan();let mut bl=b.loan();let mut cl=c.loan();let mut nv=0;let mut ne=0;
   assert_eq!(super::vertex_step::step(graph.vertex_domain(),graph.edge_domain(),v,e,&p,count,&mut nv,&mut al,&mut bl,state.token()).unwrap(),count==256);
   assert_eq!(super::edge_step::step(graph.edge_domain(),graph.vertex_domain(),e,v,&f,count,&mut ne,&mut cl,state.token()).unwrap(),count==256);assert_eq!((nv,ne,al.len(),bl.len(),cl.len()),(256,256,256,256,256));
   state.request_cancel();assert_eq!(super::vertex_step::step(graph.vertex_domain(),graph.edge_domain(),v,e,&p,count,&mut nv,&mut al,&mut bl,state.token()).unwrap_err().code,C::Cancelled);assert_eq!(super::edge_step::step(graph.edge_domain(),graph.vertex_domain(),e,v,&f,count,&mut ne,&mut cl,state.token()).unwrap_err().code,C::Cancelled);assert_eq!((nv,ne,al.len(),bl.len(),cl.len()),(256,256,256,256,256));
  }));
 }
}
#[test]fn second_append_failure_keeps_real_prefix_and_forbids_resume(){
 let graph=S::new(1,&[0],&[0],T::empty()).unwrap();with_map(graph.vertex_domain(),graph.vertex_domain(),&[0],|v|with_map(graph.edge_domain(),graph.edge_domain(),&[0],|e|{
  let p=P::from_source(&graph,&[1],&[0],T::empty()).unwrap();let mut a=narrow(1);let mut b=wide(0);let mut al=a.loan();let mut bl=b.loan();let mut next=0;
  assert_eq!(super::vertex_step::step(graph.vertex_domain(),graph.edge_domain(),v,e,&p,1,&mut next,&mut al,&mut bl,T::empty()).unwrap_err().code,C::RepresentationCapacityExceeded);assert_eq!((al.len(),bl.len(),next),(1,0,0));
  assert_eq!(super::vertex_step::step(graph.vertex_domain(),graph.edge_domain(),v,e,&p,1,&mut next,&mut al,&mut bl,T::empty()).unwrap_err().code,C::InternalInvariantViolation);assert_eq!((al.len(),bl.len(),next),(1,0,0));
 }));
}
