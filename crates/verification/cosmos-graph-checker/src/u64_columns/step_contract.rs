extern crate std;
use cosmos_foundation::{CancellationToken,CancellationState,ErrorCode};
use cosmos_graph_schema::{DirectedGraphSource,VertexU64PropertyView as F,PartialVertexU64PropertyView as P,EdgeU64PropertyView as EF,PartialEdgeU64PropertyView as EP};
use cosmos_index::check_permutation;
use super::behavior_contract::owner;
#[test]fn real_both_steps_same_state_cancel_preserves_256_and_no_tail(){
 for edge in [false,true]{for count in [256usize,257]{
 let c=CancellationToken::empty();let endpoints=std::vec![0;count];let values=std::vec![0;count];let present=std::vec![1;count];let order=(0..count as u64).collect::<std::vec::Vec<_>>();let s=DirectedGraphSource::new(count as u64,&endpoints,&endpoints,c).unwrap();
 let mut qv=owner::<u64>(count as u64);let mut qe=owner::<u64>(count as u64);let mut bits=owner::<u8>(33);let mut vq=qv.loan();let mut eq=qe.loan();let vm=check_permutation(s.vertex_domain(),s.vertex_domain(),&order,&mut vq,bits.loan(),c).unwrap();let em=check_permutation(s.edge_domain(),s.edge_domain(),&order,&mut eq,bits.loan(),c).unwrap();
 let vf=F::from_source(&s,&values,c).unwrap();let vp=P::from_source(&s,&present,&values,c).unwrap();let ef=EF::from_source(&s,&values,c).unwrap();let ep=EP::from_source(&s,&present,&values,c).unwrap();let mut next=0;let state=CancellationState::new();
 let result=if edge{super::edge_step::step(s.edge_domain(),&em,&ef,&ef,&ep,&ep,count as u64,&mut next,state.token())}else{super::vertex_step::step(s.vertex_domain(),&vm,&vf,&vf,&vp,&vp,count as u64,&mut next,state.token())};assert_eq!(result,Ok(count==256));assert_eq!(next,256);state.request_cancel();
 if count==257{let rejected=if edge{super::edge_step::step(s.edge_domain(),&em,&ef,&ef,&ep,&ep,count as u64,&mut next,state.token())}else{super::vertex_step::step(s.vertex_domain(),&vm,&vf,&vf,&vp,&vp,count as u64,&mut next,state.token())};assert_eq!(rejected.unwrap_err().code,ErrorCode::Cancelled);assert_eq!(next,256);}
 }}
}