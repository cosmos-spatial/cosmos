extern crate std;
use cosmos_foundation::{CancellationToken,ErrorCode};
use cosmos_graph_schema::{DirectedGraphSource,VertexU64PropertyView as F,PartialVertexU64PropertyView as P,EdgeU64PropertyView as EF,PartialEdgeU64PropertyView as EP};
use cosmos_memory::{OwnedBuffer,Building,BufferLayout,BufferElement};
use cosmos_index::check_permutation;
use super::check_directed_u64_columns_renumbering as check;
pub(super) fn owner<T:BufferElement>(n:u64)->OwnedBuffer<T,Building>{OwnedBuffer::try_allocate(BufferLayout::for_capacity(n).unwrap()).unwrap()}
fn run(case:usize,empty:bool){
 let c=CancellationToken::empty();let n=if empty{0}else{4};let len=n as usize;
 let os=[0,0,0,2];let ot=[0,1,1,0];let ns=if case==20{[0,1,0,1]}else{[1,1,0,1]};let nt=[3,3,1,1];
 let old=DirectedGraphSource::new(n,&os[..len],&ot[..len],c).unwrap();let new=DirectedGraphSource::new(n,&ns[..len],&nt[..len],c).unwrap();let foreign=DirectedGraphSource::new(n,&os[..len],&ot[..len],c).unwrap();
 let pv=[2,0,3,1];let pe=[1,2,3,0];let mut qv=owner::<u64>(n);let mut qe=owner::<u64>(n);let mut bits=owner::<u8>(if empty{0}else{1});let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(old.vertex_domain(),new.vertex_domain(),&pv[..len],&mut vq,bits.loan(),c).unwrap();let em=check_permutation(old.edge_domain(),new.edge_domain(),&pe[..len],&mut eq,bits.loan(),c).unwrap();
 let mut vf_new=[30,10,40,20];let mut vp_new=[u64::MAX,0,7,0];let mut vm_new=[1,1,1,0];let mut ef_new=[200,300,400,100];let mut ep_new=[0,u64::MAX,0,0];let mut em_new=[1,1,0,0];
 match case{0=>vf_new[0]=31,1=>vm_new[1]=0,2=>vp_new[1]=1,3=>ef_new[2]=401,4=>em_new[0]=0,5=>ep_new[0]=1,_=>{}}
 let vf=F::from_source(if case==10{&foreign}else{&old},&[10,20,30,40][..len],c).unwrap();let nf=F::from_source(if case==11{&foreign}else{&new},&vf_new[..len],c).unwrap();
 let vp=P::from_source(if case==12{&foreign}else{&old},&[1,0,1,1][..len],&[0,u64::MAX,u64::MAX,7][..len],c).unwrap();let np=P::from_source(if case==13{&foreign}else{&new},&vm_new[..len],&vp_new[..len],c).unwrap();
 let ef=EF::from_source(if case==14{&foreign}else{&old},&[100,200,300,400][..len],c).unwrap();let ne=EF::from_source(if case==15{&foreign}else{&new},&ef_new[..len],c).unwrap();
 let ep=EP::from_source(if case==16{&foreign}else{&old},&[0,1,1,0][..len],&[u64::MAX,0,u64::MAX,99][..len],c).unwrap();let nq=EP::from_source(if case==17{&foreign}else{&new},&em_new[..len],&ep_new[..len],c).unwrap();
 let actual=check(&old,&new,&vm,&em,&vf,&nf,&vp,&np,&ef,&ne,&ep,&nq,c);
 if case==6{assert_eq!(actual,Ok(()));}else{assert_eq!(actual.unwrap_err().code,if (10..18).contains(&case){ErrorCode::ContractMismatch}else{ErrorCode::CandidateRejected});}
}
#[test]fn hand_oracle_none_different_payloads_and_four_column_mutations(){run(6,false);for case in 0..6{run(case,false);}}
#[test]fn every_view_identity_including_empty_and_endpoint_composition(){for empty in [false,true]{for case in 10..18{run(case,empty);}}run(20,false);}
#[test]fn same_source_nontrivial_edge_automorphism_is_allowed(){
 let c=CancellationToken::empty();let s=DirectedGraphSource::new(1,&[0,0],&[0,0],c).unwrap();let mut qv=owner::<u64>(1);let mut qe=owner::<u64>(2);let mut bits=owner::<u8>(1);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(s.vertex_domain(),s.vertex_domain(),&[0],&mut vq,bits.loan(),c).unwrap();let em=check_permutation(s.edge_domain(),s.edge_domain(),&[1,0],&mut eq,bits.loan(),c).unwrap();
 let vf=F::from_source(&s,&[0],c).unwrap();let vp=P::from_source(&s,&[0],&[99],c).unwrap();let ef=EF::from_source(&s,&[7,7],c).unwrap();let ep=EP::from_source(&s,&[1,1],&[0,0],c).unwrap();
 assert_eq!(check(&s,&s,&vm,&em,&vf,&vf,&vp,&vp,&ef,&ef,&ep,&ep,c),Ok(()));
}
#[test]fn green_original_partial_edge_presence_counterexample(){
 let c=CancellationToken::empty();let old=DirectedGraphSource::new(1,&[0,0],&[0,0],c).unwrap();let new=DirectedGraphSource::new(1,&[0,0],&[0,0],c).unwrap();
 let mut qv=owner::<u64>(1);let mut qe=owner::<u64>(2);let mut bits=owner::<u8>(1);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(old.vertex_domain(),new.vertex_domain(),&[0],&mut vq,bits.loan(),c).unwrap();let em=check_permutation(old.edge_domain(),new.edge_domain(),&[1,0],&mut eq,bits.loan(),c).unwrap();
 let vf=F::from_source(&old,&[0],c).unwrap();let nf=F::from_source(&new,&[0],c).unwrap();let vp=P::from_source(&old,&[0],&[99],c).unwrap();let np=P::from_source(&new,&[0],&[0],c).unwrap();
 let ef=EF::from_source(&old,&[7,7],c).unwrap();let ne=EF::from_source(&new,&[7,7],c).unwrap();let ep=EP::from_source(&old,&[1,0],&[0,0],c).unwrap();
 let wrong=EP::from_source(&new,&[1,0],&[0,0],c).unwrap();let correct=EP::from_source(&new,&[0,1],&[0,0],c).unwrap();
 crate::check_directed_endpoint_renumbering(&old,&new,&vm,&em,c).unwrap();
 assert_eq!(check(&old,&new,&vm,&em,&vf,&nf,&vp,&np,&ef,&ne,&ep,&wrong,c).unwrap_err().code,ErrorCode::CandidateRejected);
 assert_eq!(check(&old,&new,&vm,&em,&vf,&nf,&vp,&np,&ef,&ne,&ep,&correct,c),Ok(()));
}
#[test]fn public_257_vertex_tail_and_partial_edge_presence_tail_after_true_maps(){
 for edge in [false,true]{
 let c=CancellationToken::empty();let n=if edge{1}else{257};let m=if edge{257}else{0};let endpoints=std::vec![0;m];
 let old=DirectedGraphSource::new(n,&endpoints,&endpoints,c).unwrap();let new=DirectedGraphSource::new(n,&endpoints,&endpoints,c).unwrap();
 let pv=(0..n).collect::<std::vec::Vec<_>>();let pe=(0..m as u64).collect::<std::vec::Vec<_>>();let mut qv=owner::<u64>(n);let mut qe=owner::<u64>(m as u64);let mut bits=owner::<u8>(33);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(old.vertex_domain(),new.vertex_domain(),&pv,&mut vq,bits.loan(),c).unwrap();let em=check_permutation(old.edge_domain(),new.edge_domain(),&pe,&mut eq,bits.loan(),c).unwrap();
 let values_v=std::vec![0;n as usize];let mut wrong_v=values_v.clone();let markers_v=std::vec![0;n as usize];let values_e=std::vec![0;m];let markers_e=std::vec![0;m];let mut wrong_e=markers_e.clone();
 if edge{wrong_e[256]=1;}else{wrong_v[256]=1;}
 let vf=F::from_source(&old,&values_v,c).unwrap();let nf=F::from_source(&new,&wrong_v,c).unwrap();let vp=P::from_source(&old,&markers_v,&values_v,c).unwrap();let np=P::from_source(&new,&markers_v,&values_v,c).unwrap();
 let ef=EF::from_source(&old,&values_e,c).unwrap();let ne=EF::from_source(&new,&values_e,c).unwrap();let ep=EP::from_source(&old,&markers_e,&values_e,c).unwrap();let nq=EP::from_source(&new,&wrong_e,&values_e,c).unwrap();
 assert_eq!(check(&old,&new,&vm,&em,&vf,&nf,&vp,&np,&ef,&ne,&ep,&nq,c).unwrap_err().code,ErrorCode::CandidateRejected);
 }
}
