//! 非计量纯步驱动；OwnedBuffer生命周期真实，不把测试断言/Vec计作受控宿主E。
extern crate std;
use std::vec;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode};
use cosmos_memory::{OwnedBuffer,BufferLayout,Building};

#[test]
fn copying_real_256_prefix_then_cancellation_and_late_value(){
    let mut owner=OwnedBuffer::<u64,Building>::try_allocate(BufferLayout::for_capacity(257).unwrap()).unwrap();let mut output=owner.loan();
    let mut input=vec![7u64;257];input[256]=99;let mut next=0;let state=CancellationState::new();
    assert_eq!(super::append_step::copy64_step(&input,&mut output,&mut next,state.token()),Ok(false));assert_eq!(next,256);assert_eq!(output.len(),256);
    state.request_cancel();assert_eq!(super::append_step::copy64_step(&input,&mut output,&mut next,state.token()),Err(Error::new(ErrorCode::Cancelled)));assert_eq!(output.len(),256);
    output.truncate(0).unwrap();super::append::append_words(&input,&mut output,CancellationToken::empty()).unwrap();assert_eq!(output.read(256).unwrap(),99);
}

#[test]
fn append_preflight_preserves_prefix_and_u8_bridge_rejects_other_bytes(){
    let mut owner=OwnedBuffer::<u64,Building>::try_allocate(BufferLayout::for_capacity(4).unwrap()).unwrap();let mut output=owner.loan();output.append(77).unwrap();
    assert_eq!(super::append::append_words(&[1,2,3,4],&mut output,CancellationToken::empty()),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));assert_eq!(output.as_slice(),[77]);
    assert_eq!(super::append::append_presence_words(&[0,2,1],&mut output,CancellationToken::empty()),Err(Error::new(ErrorCode::InternalInvariantViolation)));assert_eq!(output.as_slice(),[77,0]);
    let state=CancellationState::new();state.request_cancel();assert_eq!(super::append::append_words(&[],&mut output,state.token()),Err(Error::new(ErrorCode::Cancelled)));assert_eq!(output.as_slice(),[77,0]);
}
