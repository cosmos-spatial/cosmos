extern crate std;
use std::vec;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode};
use super::{DirectedRenumberedGraphLayout as Layout,DirectedRenumberedGraphCandidateView as View};
#[test]
fn exact_shape_empty_r_max_tail_and_unqualified_q(){
    let empty=[0,0,0,u64::MAX,0,0,0,0];let view=View::from_packed(&empty,CancellationToken::empty()).unwrap();assert_eq!(view.shape(),Ok((0,0,u64::MAX,0,0)));assert_eq!(view.csr_prefix().unwrap(),[0,0,0]);
    let mut words=vec![0u64;84];words[0]=4;words[1]=4;words[19]=2;words[26]=2;
    let candidate=View::from_packed(&words,CancellationToken::empty()).unwrap();assert_eq!(candidate.vertex_inverse().unwrap(),[2,0,0,0]);
    words.push(0);match View::from_packed(&words,CancellationToken::empty()){Err(e)=>assert_eq!(e,Error::new(ErrorCode::CandidateRejected)),Ok(_)=>panic!("不忽略尾字")}
    match Layout::new(u64::MAX,0,0,0){Err(e)=>assert_eq!(e,Error::new(ErrorCode::RepresentationCapacityExceeded)),Ok(_)=>panic!("n+1必须受检")}
    let state=CancellationState::new();state.request_cancel();match View::from_packed(&[],state.token()){Err(e)=>assert_eq!(e,Error::new(ErrorCode::Cancelled)),Ok(_)=>panic!("入口取消优先")}
}
