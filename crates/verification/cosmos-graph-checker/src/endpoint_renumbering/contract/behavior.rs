extern crate std;
use cosmos_foundation::{CancellationState, CancellationToken as T, ErrorCode};
use cosmos_graph_schema::DirectedGraphSource as S;
use cosmos_index::check_permutation;
use cosmos_memory::{BufferLayout, OwnedBuffer};
use super::super::check_directed_endpoint_renumbering as check;
use super::host::endpoint_round_trip;

#[test]
fn four_domain_ends_reject_even_empty_and_precancel_wins() {
    for nonempty in [false,true] {
        let a = [0]; let b = [1];
        let input_a = if nonempty { &a[..] } else { &a[..0] };
        let input_b = if nonempty { &b[..] } else { &b[..0] };
        let n = if nonempty { 2 } else { 0 };
        let p_v = [0,1]; let p_e = [0];
        let pv = &p_v[..n as usize]; let pe = &p_e[..input_a.len()];
        let old = S::new(n,input_a,input_b,T::empty()).unwrap();
        let new = S::new(n,input_a,input_b,T::empty()).unwrap();
        let foreign_old = S::new(n,input_a,input_b,T::empty()).unwrap();
        let foreign_new = S::new(n,input_a,input_b,T::empty()).unwrap();
        for wrong in 0..4 {
            let mut qv_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(n).unwrap()).unwrap();
            let mut qe_owner = OwnedBuffer::try_allocate(BufferLayout::for_capacity(pe.len() as u64).unwrap()).unwrap();
            let mut marks = OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
            let mut qv = qv_owner.loan(); let mut qe = qe_owner.loan();
            let vd_old = if wrong==0 { foreign_old.vertex_domain() } else { old.vertex_domain() };
            let vd_new = if wrong==1 { foreign_new.vertex_domain() } else { new.vertex_domain() };
            let ed_old = if wrong==2 { foreign_old.edge_domain() } else { old.edge_domain() };
            let ed_new = if wrong==3 { foreign_new.edge_domain() } else { new.edge_domain() };
            let v = check_permutation(vd_old,vd_new,pv,&mut qv,marks.loan(),T::empty()).unwrap();
            let e = check_permutation(ed_old,ed_new,pe,&mut qe,marks.loan(),T::empty()).unwrap();
            assert_eq!(check(&old,&new,&v,&e,T::empty()).unwrap_err().code,ErrorCode::ContractMismatch,"端{wrong}/非空{nonempty}");
            let state = CancellationState::new(); state.request_cancel();
            assert_eq!(check(&old,&new,&v,&e,state.token()).unwrap_err().code,ErrorCode::Cancelled);
        }
    }
}

#[test]
fn handwritten_non_involutive_different_orders_and_wrong_directions() {
    let os=[0,0,0,2]; let ot=[0,1,1,0]; let ns=[1,1,0,1]; let nt=[3,3,1,1];
    let pv=[2,0,3,1]; let pe=[1,2,3,0]; let qv=[1,3,0,2]; let qe=[3,0,1,2];
    let state=CancellationState::new();
    assert_eq!(endpoint_round_trip(4,4,&os,&ot,&ns,&nt,&pv,&pe,0,&state).unwrap().0,Ok(()));
    let bad_s=[2,1,0,1]; let bad_t=[2,3,1,1];
    for (s,t) in [(&bad_s,&nt),(&ns,&bad_t)] {
        assert_eq!(endpoint_round_trip(4,4,&os,&ot,s,t,&pv,&pe,0,&state).unwrap().0.unwrap_err().code,ErrorCode::CandidateRejected);
    }
    for (v,e) in [(&qv,&pe),(&pv,&qe),(&pe,&pv)] {
        assert_eq!(endpoint_round_trip(4,4,&os,&ot,&ns,&nt,v,e,0,&state).unwrap().0.unwrap_err().code,ErrorCode::CandidateRejected);
    }
}

#[test]
fn same_source_identity_and_nontrivial_automorphism() {
    let sources=[0,1]; let targets=[0,1];
    let source=S::new(2,&sources,&targets,T::empty()).unwrap();
    for (pv,pe,valid) in [([0,1],[0,1],true),([1,0],[1,0],true),([1,0],[0,1],false)] {
        let mut qv_owner=OwnedBuffer::try_allocate(BufferLayout::for_capacity(2).unwrap()).unwrap();
        let mut qe_owner=OwnedBuffer::try_allocate(BufferLayout::for_capacity(2).unwrap()).unwrap();
        let mut marks=OwnedBuffer::try_allocate(BufferLayout::for_capacity(1).unwrap()).unwrap();
        let mut qv=qv_owner.loan(); let mut qe=qe_owner.loan();
        let v=check_permutation(source.vertex_domain(),source.vertex_domain(),&pv,&mut qv,marks.loan(),T::empty()).unwrap();
        let e=check_permutation(source.edge_domain(),source.edge_domain(),&pe,&mut qe,marks.loan(),T::empty()).unwrap();
        let observed=check(&source,&source,&v,&e,T::empty());
        if valid { assert_eq!(observed,Ok(())); } else { assert_eq!(observed.unwrap_err().code,ErrorCode::CandidateRejected); }
    }
}

#[test]
fn public_entry_rejects_only_257th_edge_after_two_valid_maps() {
    let os=[0;257]; let ot=[1;257]; let ns=[0;257]; let mut nt=[1;257]; nt[256]=0;
    let pv=[0,1]; let pe=core::array::from_fn::<_,257,_>(|i|i as u64);
    let old=S::new(2,&os,&ot,T::empty()).unwrap();let new=S::new(2,&ns,&nt,T::empty()).unwrap();
    let mut qv_owner=OwnedBuffer::try_allocate(BufferLayout::for_capacity(2).unwrap()).unwrap();
    let mut qe_owner=OwnedBuffer::try_allocate(BufferLayout::for_capacity(257).unwrap()).unwrap();
    let mut marks=OwnedBuffer::try_allocate(BufferLayout::for_capacity(33).unwrap()).unwrap();
    let mut qv=qv_owner.loan();let mut qe=qe_owner.loan();
    // 两张生产排列在目标调用前均明确成功；排列失败不能冒充端点拒绝。
    let v=check_permutation(old.vertex_domain(),new.vertex_domain(),&pv,&mut qv,marks.loan(),T::empty()).unwrap();
    let e=check_permutation(old.edge_domain(),new.edge_domain(),&pe,&mut qe,marks.loan(),T::empty()).unwrap();
    assert_eq!(check(&old,&new,&v,&e,T::empty()).unwrap_err().code,ErrorCode::CandidateRejected);
}

#[test]
fn compare_resolves_each_real_new_domain_before_equal_numbers() {
    use cosmos_index::Domain;
    use cosmos_graph_schema::VertexKind;
    let new=Domain::<VertexKind>::new(1); let foreign=Domain::<VertexKind>::new(1);
    let good=new.position(0).unwrap(); let bad=foreign.position(0).unwrap();
    assert_eq!(super::super::compare::compare_endpoint(&new,bad,good).unwrap_err().code,ErrorCode::ContractMismatch);
    assert_eq!(super::super::compare::compare_endpoint(&new,good,bad).unwrap_err().code,ErrorCode::ContractMismatch);
    assert_eq!(super::super::compare::compare_endpoint(&new,good,good),Ok(()));
}
