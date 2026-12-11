use cosmos_foundation::{CancellationState, CancellationToken as T, ErrorCode};
use cosmos_graph_schema::DirectedGraphSource as S;
use cosmos_index::check_permutation;
use cosmos_memory::{BufferLayout,OwnedBuffer};

#[test]
fn real_step_256_cancel_keeps_next_and_final_step_has_no_tail_call() {
    let os=[0;257];let ot=[0;257];let ns=[0;257];let nt=[0;257];
    let old=S::new(1,&os,&ot,T::empty()).unwrap();let new=S::new(1,&ns,&nt,T::empty()).unwrap();
    let pv=[0];let pe=core::array::from_fn::<_,257,_>(|i|i as u64);
    let mut qv_o=OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let mut qe_o=OwnedBuffer::try_allocate(BufferLayout::for_capacity(257).unwrap()).unwrap();
    let mut marks=OwnedBuffer::try_allocate(BufferLayout::for_capacity(33).unwrap()).unwrap();
    let mut qv=qv_o.loan();let mut qe=qe_o.loan();
    let v=check_permutation(old.vertex_domain(),new.vertex_domain(),&pv,&mut qv,marks.loan(),T::empty()).unwrap();
    let e=check_permutation(old.edge_domain(),new.edge_domain(),&pe,&mut qe,marks.loan(),T::empty()).unwrap();
    let state=CancellationState::new();let mut next=0;
    assert_eq!(super::super::step::step(&old,&new,&v,&e,257,&mut next,state.token()),Ok(false));
    assert_eq!(next,256);state.request_cancel();
    assert_eq!(super::super::step::step(&old,&new,&v,&e,257,&mut next,state.token()).unwrap_err().code,ErrorCode::Cancelled);assert_eq!(next,256);
    let state=CancellationState::new();
    assert_eq!(super::super::step::step(&old,&new,&v,&e,257,&mut next,state.token()),Ok(true));assert_eq!(next,257);
    // 完成结果已交付后才请求，不再执行尾空步；真实step的完成布尔直接为true。
    state.request_cancel();assert!(state.token().is_cancelled());
    let mut invalid=258;
    assert_eq!(super::super::step::step(&old,&new,&v,&e,257,&mut invalid,T::empty()).unwrap_err().code,ErrorCode::InternalInvariantViolation);
}

#[test]
fn failed_endpoint_does_not_advance() {
    let os=[0];let ot=[0];let ns=[0];let nt=[1];
    let old=S::new(2,&os,&ot,T::empty()).unwrap();let new=S::new(2,&ns,&nt,T::empty()).unwrap();
    let pv=[0,1];let pe=[0];
    let mut qv_o=OwnedBuffer::try_allocate(BufferLayout::for_capacity(2).unwrap()).unwrap();
    let mut qe_o=OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let mut marks=OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
    let mut qv=qv_o.loan();let mut qe=qe_o.loan();
    let v=check_permutation(old.vertex_domain(),new.vertex_domain(),&pv,&mut qv,marks.loan(),T::empty()).unwrap();
    let e=check_permutation(old.edge_domain(),new.edge_domain(),&pe,&mut qe,marks.loan(),T::empty()).unwrap();
    let mut next=0;
    assert_eq!(super::super::step::step(&old,&new,&v,&e,1,&mut next,T::empty()).unwrap_err().code,ErrorCode::CandidateRejected);assert_eq!(next,0);
}

#[test]
fn real_empty_step_observes_precancel() {
    let os=[];let ot=[];let ns=[];let nt=[];let pv=[];let pe=[];
    let old=S::new(0,&os,&ot,T::empty()).unwrap();let new=S::new(0,&ns,&nt,T::empty()).unwrap();
    let mut qv_o=OwnedBuffer::try_allocate(BufferLayout::for_capacity(0).unwrap()).unwrap();
    let mut qe_o=OwnedBuffer::try_allocate(BufferLayout::for_capacity(0).unwrap()).unwrap();
    let mut marks=OwnedBuffer::try_allocate(BufferLayout::for_capacity(0).unwrap()).unwrap();
    let mut qv=qv_o.loan();let mut qe=qe_o.loan();
    let v=check_permutation(old.vertex_domain(),new.vertex_domain(),&pv,&mut qv,marks.loan(),T::empty()).unwrap();
    let e=check_permutation(old.edge_domain(),new.edge_domain(),&pe,&mut qe,marks.loan(),T::empty()).unwrap();
    let state=CancellationState::new();state.request_cancel();let mut next=0;
    assert_eq!(super::super::step::step(&old,&new,&v,&e,0,&mut next,state.token()).unwrap_err().code,ErrorCode::Cancelled);
    assert_eq!(next,0);
    assert_eq!(super::super::step::step(&old,&new,&v,&e,0,&mut next,T::empty()),Ok(true));
}
