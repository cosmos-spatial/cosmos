//! 非计量固定测试驱动：直接检查纯Loan步，不申报完整宿主E或物理计数。
extern crate std;
use std::{vec,vec::Vec};
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode};
use cosmos_graph_schema::VertexKind;
use cosmos_index::{Domain,check_permutation};
use cosmos_memory::{OwnedBuffer,BufferLayout,Building,bitmap_storage_bytes};

#[test]
fn decoder_real_prefix_256_cancel_empty_and_bad_word(){
    let mut owner=OwnedBuffer::<u8,Building>::try_allocate(BufferLayout::for_capacity(257).unwrap()).unwrap();let mut lane=owner.loan();
    let words=vec![1u64;257];let state=CancellationState::new();let mut next=0;
    assert_eq!(super::presence::decode_step(&words,&mut lane,&mut next,state.token()),Ok(false));assert_eq!(next,256);assert_eq!(lane.len(),256);
    state.request_cancel();assert_eq!(super::presence::decode_step(&words,&mut lane,&mut next,state.token()),Err(Error::new(ErrorCode::Cancelled)));assert_eq!(next,256);
    assert_eq!(super::presence::decode_presence(&[],&mut lane,state.token()),Err(Error::new(ErrorCode::Cancelled)));assert_eq!(lane.len(),256);
    let bad=[0,1,256,1];assert_eq!(super::presence::decode_presence(&bad,&mut lane,CancellationToken::empty()),Err(Error::new(ErrorCode::CandidateRejected)));assert_eq!(lane.as_slice(),[0,1]);
    assert_eq!(super::presence::decode_presence(&[257],&mut lane,CancellationToken::empty()),Err(Error::new(ErrorCode::CandidateRejected)));assert_eq!(lane.len(),0);
    let mut cursor=0;assert_eq!(super::presence::decode_step(&[1],&mut lane,&mut cursor,CancellationToken::empty()),Ok(true));assert_eq!(cursor,1);
    let mut inconsistent=0;assert_eq!(super::presence::decode_step(&[1],&mut lane,&mut inconsistent,CancellationToken::empty()),Err(Error::new(ErrorCode::InternalInvariantViolation)));
}

#[test]
fn final_mapping_last_257th_word_and_real_mid_step_cancel(){
    let old=Domain::<VertexKind>::new(257);let new=Domain::<VertexKind>::new(257);let p:Vec<u64>=(0..257).collect();
    let mut q=OwnedBuffer::<u64,Building>::try_allocate(BufferLayout::for_capacity(257).unwrap()).unwrap();let mut bits=OwnedBuffer::<u8,Building>::try_allocate(BufferLayout::for_capacity(bitmap_storage_bytes(257).unwrap() as u64).unwrap()).unwrap();
    let mut qloan=q.loan();let map=check_permutation(&old,&new,&p,&mut qloan,bits.loan(),CancellationToken::empty()).unwrap();
    let mut stored_q=p.clone();stored_q[256]=0;
    assert_eq!(super::mappings::check_mapping(&old,&new,&map,&p,&p,&stored_q,CancellationToken::empty()),Err(Error::new(ErrorCode::CandidateRejected)));
    let state=CancellationState::new();let mut next=0;assert_eq!(super::mappings::mapping_step(&old,&new,&map,&p,&p,&p,257,&mut next,state.token()),Ok(false));assert_eq!(next,256);
    state.request_cancel();assert_eq!(super::mappings::mapping_step(&old,&new,&map,&p,&p,&p,257,&mut next,state.token()),Err(Error::new(ErrorCode::Cancelled)));assert_eq!(next,256);
}
