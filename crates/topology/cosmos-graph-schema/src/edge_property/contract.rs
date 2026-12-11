use cosmos_foundation::{CancellationToken,ErrorCode};
use crate::{DirectedGraphSource,EdgeU64PropertyView as F,PartialEdgeU64PropertyView as P};
#[test]
fn typed_values_option_zero_max_and_foreign_identity_even_none(){
 let c=CancellationToken::empty();let a=DirectedGraphSource::new(1,&[0,0,0],&[0,0,0],c).unwrap();let b=DirectedGraphSource::new(1,&[0,0,0],&[0,0,0],c).unwrap();
 let f=F::from_source(&a,&[0,u64::MAX,7],c).unwrap();let p=P::from_source(&a,&[1,1,0],&[0,u64::MAX,99],c).unwrap();
 assert_eq!(f.len(),3);assert_eq!(p.len(),3);
 assert_eq!(f.read(a.edge_domain().position(1).unwrap()),Ok(u64::MAX));
 assert_eq!(p.read(a.edge_domain().position(0).unwrap()),Ok(Some(0)));
 assert_eq!(p.read(a.edge_domain().position(1).unwrap()),Ok(Some(u64::MAX)));
 assert_eq!(p.read(a.edge_domain().position(2).unwrap()),Ok(None));
 assert_eq!(p.read(b.edge_domain().position(2).unwrap()).unwrap_err().code,ErrorCode::ContractMismatch);
 assert_eq!(f.check_source(&b).unwrap_err().code,ErrorCode::ContractMismatch);
 assert_eq!(p.check_source(&b).unwrap_err().code,ErrorCode::ContractMismatch);
}
#[test]
fn both_lengths_and_all_marker_values_checked(){
 let c=CancellationToken::empty();let a=DirectedGraphSource::new(1,&[0,0],&[0,0],c).unwrap();
 assert_eq!(F::from_source(&a,&[0],c).err().unwrap().code,ErrorCode::CandidateRejected);
 assert_eq!(P::from_source(&a,&[1,1],&[0],c).err().unwrap().code,ErrorCode::CandidateRejected);
 assert_eq!(P::from_source(&a,&[1],&[0,0],c).err().unwrap().code,ErrorCode::CandidateRejected);
 for bad in [2,255]{assert_eq!(P::from_source(&a,&[0,bad],&[0,0],c).err().unwrap().code,ErrorCode::CandidateRejected);}
}
#[test]
fn empty_source_identity_and_cancel_before_empty(){
 let c=CancellationToken::empty();let a=DirectedGraphSource::new(0,&[],&[],c).unwrap();let b=DirectedGraphSource::new(0,&[],&[],c).unwrap();
 let f=F::from_source(&a,&[],c).unwrap();let p=P::from_source(&a,&[],&[],c).unwrap();
 assert_eq!(f.check_source(&b).unwrap_err().code,ErrorCode::ContractMismatch);assert_eq!(p.check_source(&b).unwrap_err().code,ErrorCode::ContractMismatch);
 let state=cosmos_foundation::CancellationState::new();state.request_cancel();
 assert_eq!(P::from_source(&a,&[],&[],state.token()).err().unwrap().code,ErrorCode::Cancelled);
}