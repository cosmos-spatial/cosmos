use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode};
use cosmos_index::U64KeySource;
use super::{OwnedSourceTreeLayout as L,OwnedSourceTreeCandidateView as V,decode_owned_source_tree};
struct K;
#[test]
fn exact_empty_head_shapes_source_identity_and_unchecked_key_content(){
 let token=CancellationToken::empty();let empty=U64KeySource::<K>::new(&[]).unwrap();let other=U64KeySource::<K>::new(&[]).unwrap();
 let layout=L::new(0).unwrap();assert_eq!(layout.tree_start(),1);assert_eq!(layout.element_count(),1);assert_eq!(layout.allocation_layout().allocation_bytes(),8);
 let view=V::from_packed(&empty,&[0],token).unwrap();assert_eq!(view.check_source(&other),Err(Error::new(ErrorCode::ContractMismatch)));assert_eq!(view.tree_view(token).unwrap().node_count(),0);
 for bad in [&[][..],&[0,0][..],&[1][..]]{assert_eq!(decode_owned_source_tree(bad,token).err(),Some(Error::new(ErrorCode::CandidateRejected)));}
 assert_eq!(L::new(u64::MAX).err(),Some(Error::new(ErrorCode::RepresentationCapacityExceeded)));
 let source=U64KeySource::<K>::new(&[29]).unwrap();let view=V::from_packed(&source,&[1,99,0,0],token).unwrap();assert_eq!(view.key_value(0).unwrap(),99);
 assert_eq!(view.key_value(1),Err(Error::new(ErrorCode::InternalInvariantViolation)));
 assert_eq!(V::from_packed(&empty,&[1,99,0,0],token).err(),Some(Error::new(ErrorCode::CandidateRejected)));
 let state=CancellationState::new();state.request_cancel();assert_eq!(decode_owned_source_tree(&[u64::MAX],state.token()).err(),Some(Error::new(ErrorCode::Cancelled)));
}
