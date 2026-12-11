extern crate std;
use super::behavior_contract::with_map;use cosmos_foundation::{CancellationState,CancellationToken as T,ErrorCode as C};use cosmos_graph_schema::{DirectedGraphSource as S,EdgeVertexReferenceView as F,PartialVertexEdgeReferenceView as P};
#[test]fn both_real_steps_256_257_cancel_and_error_do_not_advance(){
 for count in [256,257]{let src=std::vec![0_u64;count];let dst=std::vec![0_u64;count];let values=std::vec![0_u64;count];let mut wrong=values.clone();if count==257{wrong[256]=1;}let present=std::vec![1_u8;count];let order:std::vec::Vec<u64>=(0..count as u64).collect();let graph=S::new(count as u64,&src,&dst,T::empty()).unwrap();
  with_map(graph.vertex_domain(),graph.vertex_domain(),&order,|v|with_map(graph.edge_domain(),graph.edge_domain(),&order,|e|{
   let f=F::from_source(&graph,&values,T::empty()).unwrap();let nf=F::from_source(&graph,&wrong,T::empty()).unwrap();let p=P::from_source(&graph,&present,&values,T::empty()).unwrap();let np=P::from_source(&graph,&present,&wrong,T::empty()).unwrap();let state=CancellationState::new();let mut nv=0;let mut ne=0;
   assert_eq!(super::vertex_step::step(graph.vertex_domain(),graph.edge_domain(),v,e,&p,&np,count as u64,&mut nv,state.token()).unwrap(),count==256);
   assert_eq!(super::edge_step::step(graph.edge_domain(),graph.vertex_domain(),e,v,&f,&nf,count as u64,&mut ne,state.token()).unwrap(),count==256);assert_eq!((nv,ne),(256,256));
   if count==257{assert_eq!(super::vertex_step::step(graph.vertex_domain(),graph.edge_domain(),v,e,&p,&np,count as u64,&mut nv,state.token()).unwrap_err().code,C::CandidateRejected);assert_eq!(super::edge_step::step(graph.edge_domain(),graph.vertex_domain(),e,v,&f,&nf,count as u64,&mut ne,state.token()).unwrap_err().code,C::CandidateRejected);assert_eq!((nv,ne),(256,256));}
   state.request_cancel();assert_eq!(super::vertex_step::step(graph.vertex_domain(),graph.edge_domain(),v,e,&p,&p,count as u64,&mut nv,state.token()).unwrap_err().code,C::Cancelled);assert_eq!(super::edge_step::step(graph.edge_domain(),graph.vertex_domain(),e,v,&f,&f,count as u64,&mut ne,state.token()).unwrap_err().code,C::Cancelled);assert_eq!((nv,ne),(256,256));
  }));
 }
}
