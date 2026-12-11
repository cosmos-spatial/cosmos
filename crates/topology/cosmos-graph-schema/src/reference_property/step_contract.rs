use cosmos_foundation::{CancellationState,CancellationToken as T,ErrorCode as C};
#[test]fn real_scans_256_257_cancel_and_rejection_preserve_cursor(){
 for count in [256,257]{let values=[0_u64;257];let present=[1_u8;257];let state=CancellationState::new();
  let mut f=0;let mut p=0;
  assert_eq!(super::full_step::step(&values[..count],1,count,&mut f,state.token()).unwrap(),count==256);
  assert_eq!(super::partial_step::step(&present[..count],&values[..count],1,count,&mut p,state.token()).unwrap(),count==256);
  assert_eq!((f,p),(256,256));
  state.request_cancel();
  assert_eq!(super::full_step::step(&values[..count],1,count,&mut f,state.token()).unwrap_err().code,C::Cancelled);
  assert_eq!(super::partial_step::step(&present[..count],&values[..count],1,count,&mut p,state.token()).unwrap_err().code,C::Cancelled);assert_eq!((f,p),(256,256));
 }
 let mut values=[0_u64;257];values[256]=1;let mut next=0;
 assert!(!super::full_step::step(&values,1,257,&mut next,T::empty()).unwrap());
 assert_eq!(super::full_step::step(&values,1,257,&mut next,T::empty()).unwrap_err().code,C::CandidateRejected);assert_eq!(next,256);
 let mut markers=[0_u8;257];markers[256]=255;next=0;
 assert!(!super::partial_step::step(&markers,&[u64::MAX;257],0,257,&mut next,T::empty()).unwrap());
 assert_eq!(super::partial_step::step(&markers,&values,1,257,&mut next,T::empty()).unwrap_err().code,C::CandidateRejected);assert_eq!(next,256);
 next=2;assert_eq!(super::full_step::step(&[],0,0,&mut next,T::empty()).unwrap_err().code,C::InternalInvariantViolation);
}
