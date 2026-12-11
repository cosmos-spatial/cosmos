use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode};
use cosmos_index::Domain;
use crate::{DirectedGraphSource,OriginalSourceKind,VertexOriginsView as V,EdgeOriginsView as E};
#[test]fn origins_full_order_repeats_unused_r_and_total_not_domain_size(){
 let c=CancellationToken::empty();let s=DirectedGraphSource::new(2,&[0],&[1],c).unwrap();let r=Domain::<OriginalSourceKind>::new(4);
 let v=V::from_source(&s,&r,&[0,5,5],&[2,0,2,1,2],c).unwrap();let e=E::from_source(&s,&r,&[0,2],&[1,1],c).unwrap();
 assert_eq!(v.len(),2);assert_eq!(e.len(),1);assert_eq!(v.total_target_count(),Ok(5));assert_eq!(e.total_target_count(),Ok(2));
 let p=s.vertex_domain().position(0).unwrap();assert_eq!(v.target_count(p),Ok(5));
 assert_eq!((0..5).map(|i|r.resolve(v.target_at(p,i).unwrap()).unwrap()).collect::<std::vec::Vec<_>>(),[2,0,2,1,2]);
 assert_eq!(v.target_count(s.vertex_domain().position(1).unwrap()),Ok(0));
 // 只声明而不被引用的R位置仍保留；关系不签发外部业务覆盖。
 assert_eq!(r.len(),4);
}
extern crate std;
#[test]fn origins_both_domains_including_empty_r_and_same_length_sources(){
 let c=CancellationToken::empty();let a=DirectedGraphSource::new(1,&[],&[],c).unwrap();let b=DirectedGraphSource::new(1,&[],&[],c).unwrap();
 let ra=Domain::<OriginalSourceKind>::new(0);let rb=Domain::<OriginalSourceKind>::new(0);
 let v=V::from_source(&a,&ra,&[0,0],&[],c).unwrap();let e=E::from_source(&a,&ra,&[0],&[],c).unwrap();
 assert_eq!(v.check_binding(&a,&ra),Ok(()));assert_eq!(e.check_binding(&a,&ra),Ok(()));
 for result in [v.check_binding(&b,&ra),v.check_binding(&a,&rb),e.check_binding(&b,&ra),e.check_binding(&a,&rb)]{assert_eq!(result.unwrap_err().code,ErrorCode::ContractMismatch);}
 assert_eq!(v.total_target_count(),Ok(0));assert_eq!(e.total_target_count(),Ok(0));
}
#[test]fn origins_malformed_offsets_targets_and_cancel_reject_before_view(){
 let c=CancellationToken::empty();let s=DirectedGraphSource::new(2,&[0],&[1],c).unwrap();let r=Domain::<OriginalSourceKind>::new(2);
 for (o,t) in [(&[0,2,1][..],&[0][..]),(&[0,1,2][..],&[0,2][..]),(&[1,1,1][..],&[0][..]),(&[0,1][..],&[0][..])]{assert_eq!(V::from_source(&s,&r,o,t,c).err().unwrap().code,ErrorCode::CandidateRejected);}
 assert_eq!(E::from_source(&s,&r,&[0,1],&[2],c).err().unwrap().code,ErrorCode::CandidateRejected);
 let state=CancellationState::new();state.request_cancel();assert_eq!(V::from_source(&s,&r,&[0,0,0],&[],state.token()).err().unwrap().code,ErrorCode::Cancelled);
}
