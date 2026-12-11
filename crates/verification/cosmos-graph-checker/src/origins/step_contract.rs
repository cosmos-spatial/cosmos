extern crate std;
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode};
use cosmos_graph_schema::{DirectedGraphSource,OriginalSourceKind,VertexOriginsView as V,EdgeOriginsView as E};
use cosmos_index::{Domain,check_permutation};
use super::behavior_contract::owner;
#[test]fn origins_real_vertex_edge_units_long_rows_empty_rows_and_same_state_cancel(){
 for edge in [false,true]{for scenario in [0,1,2]{
 let empty=scenario==2;let count=if empty{257}else{1};let width=if empty{0}else if scenario==0{257}else{255};
 let c=CancellationToken::empty();let endpoints=std::vec![0;count];let s=DirectedGraphSource::new(count as u64,&endpoints,&endpoints,c).unwrap();let r=Domain::<OriginalSourceKind>::new(1);
 let order=(0..count as u64).collect::<std::vec::Vec<_>>();let mut qv=owner::<u64>(count as u64);let mut qe=owner::<u64>(count as u64);let mut bits=owner::<u8>(33);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(s.vertex_domain(),s.vertex_domain(),&order,&mut vq,bits.loan(),c).unwrap();let em=check_permutation(s.edge_domain(),s.edge_domain(),&order,&mut eq,bits.loan(),c).unwrap();
 let offsets=if empty{std::vec![0;258]}else{std::vec![0,width as u64]};let values=std::vec![0;width];let ov=V::from_source(&s,&r,&offsets,&values,c).unwrap();let oe=E::from_source(&s,&r,&offsets,&values,c).unwrap();
 let mut row=0;let mut slot=0;let mut length=0;let mut active=false;let state=CancellationState::new();
 let result=if edge{super::edge_step::step(s.edge_domain(),&em,&oe,&oe,&r,count as u64,&mut row,&mut slot,&mut length,&mut active,state.token())}else{super::vertex_step::step(s.vertex_domain(),&vm,&ov,&ov,&r,count as u64,&mut row,&mut slot,&mut length,&mut active,state.token())};
 assert_eq!(result,Ok(scenario==1));assert_eq!((row,slot,length,active),match scenario{0=>(0,255,257,true),1=>(1,0,0,false),_=>(256,0,0,false)});
 state.request_cancel();if scenario!=1{let before=(row,slot,length,active);
 let result=if edge{super::edge_step::step(s.edge_domain(),&em,&oe,&oe,&r,count as u64,&mut row,&mut slot,&mut length,&mut active,state.token())}else{super::vertex_step::step(s.vertex_domain(),&vm,&ov,&ov,&r,count as u64,&mut row,&mut slot,&mut length,&mut active,state.token())};
 assert_eq!(result.unwrap_err().code,ErrorCode::Cancelled);assert_eq!((row,slot,length,active),before);}
 }}
}
