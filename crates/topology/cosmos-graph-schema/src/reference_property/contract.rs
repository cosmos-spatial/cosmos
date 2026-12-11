use super::{EdgeVertexReferenceView as F,PartialVertexEdgeReferenceView as P};
use crate::DirectedGraphSource as S;
use cosmos_foundation::{CancellationState,CancellationToken as T,ErrorCode as C};
#[test]fn shapes_markers_targets_and_none_payload(){
 let t=T::empty();let s=S::new(2,&[0,1],&[1,0],t).unwrap();
 for values in [&[0_u64][..],&[0,1,0][..],&[0,2][..],&[0,u64::MAX][..]]{assert_eq!(F::from_source(&s,values,t).err().unwrap().code,C::CandidateRejected);}
 assert_eq!(P::from_source(&s,&[1],&[0,1],t).err().unwrap().code,C::CandidateRejected);
 assert_eq!(P::from_source(&s,&[1,0],&[0],t).err().unwrap().code,C::CandidateRejected);
 for marker in [2,255]{assert_eq!(P::from_source(&s,&[0,marker],&[u64::MAX,0],t).err().unwrap().code,C::CandidateRejected);}
 for target in [2,u64::MAX]{assert_eq!(P::from_source(&s,&[0,1],&[u64::MAX,target],t).err().unwrap().code,C::CandidateRejected);}
 let p=P::from_source(&s,&[0,1],&[u64::MAX,0],t).unwrap();assert!(p.read(s.vertex_domain().position(0).unwrap()).unwrap().is_none());
 assert_eq!(s.edge_domain().resolve(p.read(s.vertex_domain().position(1).unwrap()).unwrap().unwrap()).unwrap(),0);
}
#[test]fn typed_reads_and_foreign_identity_even_none_or_empty(){
 let t=T::empty();let a=S::new(2,&[0],&[1],t).unwrap();let b=S::new(2,&[0],&[1],t).unwrap();
 let f=F::from_source(&a,&[1],t).unwrap();let p=P::from_source(&a,&[0,1],&[u64::MAX,0],t).unwrap();
 assert_eq!(f.len(),1);assert_eq!(p.len(),2);assert_eq!(a.vertex_domain().resolve(f.read(a.edge_domain().position(0).unwrap()).unwrap()).unwrap(),1);
 assert_eq!(f.read(b.edge_domain().position(0).unwrap()).err().unwrap().code,C::ContractMismatch);
 assert_eq!(p.read(b.vertex_domain().position(0).unwrap()).err().unwrap().code,C::ContractMismatch);
 assert_eq!(f.check_source(&b).unwrap_err().code,C::ContractMismatch);assert_eq!(p.check_source(&b).unwrap_err().code,C::ContractMismatch);
 let e1=S::new(0,&[],&[],t).unwrap();let e2=S::new(0,&[],&[],t).unwrap();
 assert_eq!(F::from_source(&e1,&[],t).unwrap().check_source(&e2).unwrap_err().code,C::ContractMismatch);
 assert_eq!(P::from_source(&e1,&[],&[],t).unwrap().check_source(&e2).unwrap_err().code,C::ContractMismatch);
 let z1=S::new(2,&[],&[],t).unwrap();let z2=S::new(2,&[],&[],t).unwrap();let p=P::from_source(&z1,&[0,0],&[u64::MAX,0],t).unwrap();
 assert_eq!(p.check_source(&z2).unwrap_err().code,C::ContractMismatch);
 assert_eq!(P::from_source(&z1,&[0,1],&[u64::MAX,0],t).err().unwrap().code,C::CandidateRejected);
}
#[test]fn pre_cancel_has_priority_over_shape_and_range(){
 let t=T::empty();let s=S::new(1,&[0],&[0],t).unwrap();let state=CancellationState::new();state.request_cancel();
 assert_eq!(F::from_source(&s,&[u64::MAX,u64::MAX],state.token()).err().unwrap().code,C::Cancelled);
 assert_eq!(P::from_source(&s,&[255],&[],state.token()).err().unwrap().code,C::Cancelled);
}
