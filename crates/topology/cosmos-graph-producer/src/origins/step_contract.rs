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
 let mut emitted=0;let mut a=owner::<u64>(count as u64+1);let mut b=owner::<u64>(width as u64);let mut al=a.loan();let mut bl=b.loan();al.append(0).unwrap();
 let result=if edge{super::edge_step::step(s.edge_domain(),&em,&oe,&r,count as u64,width as u64,&mut row,&mut slot,&mut length,&mut emitted,&mut active,&mut al,&mut bl,state.token())}else{super::vertex_step::step(s.vertex_domain(),&vm,&ov,&r,count as u64,width as u64,&mut row,&mut slot,&mut length,&mut emitted,&mut active,&mut al,&mut bl,state.token())};
 assert_eq!(result,Ok(scenario==1));assert_eq!((row,slot,length,emitted,active),match scenario{0=>(0,255,257,255,true),1=>(1,0,0,255,false),_=>(256,0,0,0,false)});
 assert_eq!((al.len(),bl.len()),match scenario{0=>(1,255),1=>(2,255),_=>(257,0)});
 state.request_cancel();if scenario!=1{
 let before=(row,slot,length,emitted,active,al.as_slice().to_vec(),bl.as_slice().to_vec());
 let result=if edge{super::edge_step::step(s.edge_domain(),&em,&oe,&r,count as u64,width as u64,&mut row,&mut slot,&mut length,&mut emitted,&mut active,&mut al,&mut bl,state.token())}else{super::vertex_step::step(s.vertex_domain(),&vm,&ov,&r,count as u64,width as u64,&mut row,&mut slot,&mut length,&mut emitted,&mut active,&mut al,&mut bl,state.token())};
 assert_eq!(result.unwrap_err().code,ErrorCode::Cancelled);assert_eq!((row,slot,length,emitted,active,al.as_slice().to_vec(),bl.as_slice().to_vec()),before);
 }
 }}
}
#[test]fn origins_final_offset_append_failure_keeps_true_target_prefix_and_cannot_resume(){
 for edge in [false,true]{let c=CancellationToken::empty();let s=DirectedGraphSource::new(2,&[0,0],&[0,0],c).unwrap();let r=Domain::<OriginalSourceKind>::new(1);let ov=V::from_source(&s,&r,&[0,1,2],&[0,0],c).unwrap();let oe=E::from_source(&s,&r,&[0,1,2],&[0,0],c).unwrap();
 let mut qv=owner::<u64>(2);let mut qe=owner::<u64>(2);let mut bits=owner::<u8>(1);let mut vq=qv.loan();let mut eq=qe.loan();let vm=check_permutation(s.vertex_domain(),s.vertex_domain(),&[0,1],&mut vq,bits.loan(),c).unwrap();let em=check_permutation(s.edge_domain(),s.edge_domain(),&[0,1],&mut eq,bits.loan(),c).unwrap();
 // 仅测试私有helper故障出口，故意绕过公开四容量准入，不构成可恢复协议。
 let mut a=owner::<u64>(1);let mut b=owner::<u64>(2);let mut al=a.loan();let mut bl=b.loan();al.append(0).unwrap();let mut row=0;let mut slot=0;let mut length=0;let mut emitted=0;let mut active=false;
 if edge{super::edge_head::head(s.edge_domain(),&em,&oe,emitted,&mut row,&mut length,&mut active,&mut al).unwrap();}else{super::vertex_head::head(s.vertex_domain(),&vm,&ov,emitted,&mut row,&mut length,&mut active,&mut al).unwrap();}
 let error=if edge{super::edge_emit::emit(s.edge_domain(),&em,&oe,&r,&mut row,&mut slot,&mut length,&mut emitted,&mut active,&mut al,&mut bl)}else{super::vertex_emit::emit(s.vertex_domain(),&vm,&ov,&r,&mut row,&mut slot,&mut length,&mut emitted,&mut active,&mut al,&mut bl)}.unwrap_err();
 assert_eq!(error.code,ErrorCode::RepresentationCapacityExceeded);assert_eq!((row,slot,length,emitted,active),(0,1,1,1,true));assert_eq!(al.as_slice(),[0]);assert_eq!(bl.as_slice(),[0]);
 let rejected=if edge{super::edge_step::step(s.edge_domain(),&em,&oe,&r,2,2,&mut row,&mut slot,&mut length,&mut emitted,&mut active,&mut al,&mut bl,c)}else{super::vertex_step::step(s.vertex_domain(),&vm,&ov,&r,2,2,&mut row,&mut slot,&mut length,&mut emitted,&mut active,&mut al,&mut bl,c)};
 assert_eq!(rejected.unwrap_err().code,ErrorCode::InternalInvariantViolation);assert_eq!((row,slot,length,emitted,active),(0,1,1,1,true));assert_eq!(al.as_slice(),[0]);assert_eq!(bl.as_slice(),[0]);
 }
}
