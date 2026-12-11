extern crate std;
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind};
use cosmos_index::{Domain,check_permutation};
use super::{step::step,behavior_contract::owner};

#[test] fn real_step_256_completes_257_cancels_without_tail_work(){
 for m in [256,257]{let values=std::vec![0_u64;m];let pe:std::vec::Vec<u64>=(0..m as u64).collect();let c=CancellationToken::empty();let state=CancellationState::new();
 let old=DirectedGraphSource::new(1,&values,&values,c).unwrap();let nv=Domain::<VertexKind>::new(1);let ne=Domain::<EdgeKind>::new(m as u64);
 let mut qv=owner::<u64>(1);let mut qe=owner::<u64>(m as u64);let mut bits=owner::<u8>((m as u64+7)/8);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(old.vertex_domain(),&nv,&[0],&mut vq,bits.loan(),c).unwrap();let em=check_permutation(old.edge_domain(),&ne,&pe,&mut eq,bits.loan(),c).unwrap();
 let mut so=owner::<u64>(m as u64);let mut to=owner::<u64>(m as u64);let mut s=so.loan();let mut t=to.loan();let mut next=0;
 assert_eq!(step(&old,&nv,&ne,&vm,&em,m,&mut next,&mut s,&mut t,state.token()).unwrap(),m==256);assert_eq!((s.len(),t.len(),next),(256,256,256));
 state.request_cancel();if m==257{assert_eq!(step(&old,&nv,&ne,&vm,&em,m,&mut next,&mut s,&mut t,state.token()).unwrap_err().code,ErrorCode::Cancelled);assert_eq!((s.len(),t.len(),next),(256,256,256));}
 }
}
#[test] fn second_append_real_failure_leaves_unequal_prefix_and_refuses_resume(){
 let c=CancellationToken::empty();let old=DirectedGraphSource::new(1,&[0],&[0],c).unwrap();let nv=Domain::<VertexKind>::new(1);let ne=Domain::<EdgeKind>::new(1);
 let mut qv=owner::<u64>(1);let mut qe=owner::<u64>(1);let mut bits=owner::<u8>(1);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(old.vertex_domain(),&nv,&[0],&mut vq,bits.loan(),c).unwrap();let em=check_permutation(old.edge_domain(),&ne,&[0],&mut eq,bits.loan(),c).unwrap();
 let mut so=owner::<u64>(1);let mut to=owner::<u64>(0);let mut s=so.loan();let mut t=to.loan();let mut next=0;
 assert_eq!(step(&old,&nv,&ne,&vm,&em,1,&mut next,&mut s,&mut t,c).unwrap_err().code,ErrorCode::RepresentationCapacityExceeded);
 assert_eq!((s.len(),t.len(),next),(1,0,0));assert_eq!(s.as_slice(),[0]);
 assert_eq!(step(&old,&nv,&ne,&vm,&em,1,&mut next,&mut s,&mut t,c).unwrap_err().code,ErrorCode::InternalInvariantViolation);assert_eq!((s.len(),t.len(),next),(1,0,0));
}
#[test] fn empty_step_cancel_and_invalid_cursor_or_either_prefix(){
 let c=CancellationToken::empty();let old=DirectedGraphSource::new(0,&[],&[],c).unwrap();let mut qv=owner::<u64>(0);let mut qe=owner::<u64>(0);let mut bits=owner::<u8>(0);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(old.vertex_domain(),old.vertex_domain(),&[],&mut vq,bits.loan(),c).unwrap();let em=check_permutation(old.edge_domain(),old.edge_domain(),&[],&mut eq,bits.loan(),c).unwrap();
 let mut so=owner::<u64>(1);let mut to=owner::<u64>(1);let mut s=so.loan();let mut t=to.loan();let mut next=0;
 assert!(step(&old,old.vertex_domain(),old.edge_domain(),&vm,&em,0,&mut next,&mut s,&mut t,c).unwrap());
 let state=CancellationState::new();state.request_cancel();assert_eq!(step(&old,old.vertex_domain(),old.edge_domain(),&vm,&em,0,&mut next,&mut s,&mut t,state.token()).unwrap_err().code,ErrorCode::Cancelled);
 next=1;assert_eq!(step(&old,old.vertex_domain(),old.edge_domain(),&vm,&em,0,&mut next,&mut s,&mut t,c).unwrap_err().code,ErrorCode::InternalInvariantViolation);
 next=0;s.append(0).unwrap();assert_eq!(step(&old,old.vertex_domain(),old.edge_domain(),&vm,&em,0,&mut next,&mut s,&mut t,c).unwrap_err().code,ErrorCode::InternalInvariantViolation);
 s.truncate(0).unwrap();t.append(0).unwrap();assert_eq!(step(&old,old.vertex_domain(),old.edge_domain(),&vm,&em,0,&mut next,&mut s,&mut t,c).unwrap_err().code,ErrorCode::InternalInvariantViolation);
}
