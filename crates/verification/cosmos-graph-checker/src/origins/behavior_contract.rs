extern crate std;
use cosmos_foundation::{CancellationToken,ErrorCode};
use cosmos_graph_schema::{DirectedGraphSource,OriginalSourceKind,VertexOriginsView as V,EdgeOriginsView as E};
use cosmos_index::{Domain,check_permutation};use cosmos_memory::{OwnedBuffer,Building,BufferLayout,BufferElement};
use super::check_directed_origins_renumbering as check;
pub(super) fn owner<T:BufferElement>(n:u64)->OwnedBuffer<T,Building>{OwnedBuffer::try_allocate(BufferLayout::for_capacity(n).unwrap()).unwrap()}
fn exercise(case:usize,empty:bool){
 let c=CancellationToken::empty();let n=if empty{1}else{4};let m=if empty{0}else{4};let os=[0,0,0,2];let ot=[0,1,1,0];let ns=if case==20{[0,1,0,1]}else{[1,1,0,1]};let nt=[3,3,1,1];
 let old=DirectedGraphSource::new(n,&os[..m],&ot[..m],c).unwrap();let new=DirectedGraphSource::new(n,&ns[..m],&nt[..m],c).unwrap();let foreign=DirectedGraphSource::new(n,&os[..m],&ot[..m],c).unwrap();
 let r=Domain::<OriginalSourceKind>::new(if empty{0}else{5});let wrong=Domain::<OriginalSourceKind>::new(if empty{0}else{5});
 let p_v=if empty{[0,0,0,0]}else{[2,0,3,1]};let p_e=[1,2,3,0];let mut qv=owner::<u64>(n);let mut qe=owner::<u64>(m as u64);let mut bits=owner::<u8>(1);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(old.vertex_domain(),new.vertex_domain(),&p_v[..n as usize],&mut vq,bits.loan(),c).unwrap();let em=check_permutation(old.edge_domain(),new.edge_domain(),&p_e[..m],&mut eq,bits.loan(),c).unwrap();
 let mut vo=[0,1,4,6,6];let mut vt=std::vec![1,2,0,2,3,1];let mut eo=[0,2,4,5,5];let mut et=std::vec![3,3,0,2,1];
 match case{0=>vt.swap(1,2),1=>{vt.remove(3);vo=[0,1,3,5,5];},2=>{vt.push(4);vo=[0,1,4,7,7];},3=>vo=[0,2,4,6,6],4=>vt=std::vec![3,0,1,0,2,3],5=>et.swap(2,3),6=>{et.remove(1);eo=[0,1,3,4,4];},7=>eo=[0,1,4,5,5],8=>{et.push(4);eo=[0,2,4,6,6];},_=>{}}
 let zeros=[0,0,0,0,0];
 let ov=V::from_source(if case==16{&foreign}else{&old},if case==10{&wrong}else{&r},if empty{&zeros[..2]}else{&[0,3,3,4,6]},if empty{&[]}else{&[2,0,2,1,3,1]},c).unwrap();
 let nv=V::from_source(if case==14{&foreign}else{&new},if case==11{&wrong}else{&r},if empty{&zeros[..2]}else{&vo},if empty{&[]}else{&vt},c).unwrap();
 let oe=E::from_source(if case==17{&foreign}else{&old},if case==12{&wrong}else{&r},if empty{&zeros[..1]}else{&[0,0,2,4,5]},if empty{&[]}else{&[3,3,0,2,1]},c).unwrap();
 let ne=E::from_source(if case==15{&foreign}else{&new},if case==13{&wrong}else{&r},if empty{&zeros[..1]}else{&eo},if empty{&[]}else{&et},c).unwrap();
 let actual=check(&old,&new,&vm,&em,&r,&ov,&nv,&oe,&ne,c);
 if case==9{assert_eq!(actual,Ok(()));}else{assert_eq!(actual.unwrap_err().code,if (10..18).contains(&case){ErrorCode::ContractMismatch}else{ErrorCode::CandidateRejected});}
}
#[test]fn origins_hand_oracle_row_order_repetition_addition_and_fixed_r_mutations(){exercise(9,false);for case in 0..9{exercise(case,false);}}
#[test]fn origins_all_four_r_bindings_including_empty_and_same_length_foreign_source(){for empty in [false,true]{for case in 10..18{exercise(case,empty);}}exercise(20,false);}
#[test]fn origins_original_empty_binding_counterexample_now_rejects_and_correct_passes(){exercise(11,true);exercise(9,true);}
#[test]fn origins_same_source_nontrivial_parallel_edge_automorphism(){
 let c=CancellationToken::empty();let s=DirectedGraphSource::new(1,&[0,0],&[0,0],c).unwrap();let r=Domain::<OriginalSourceKind>::new(1);let ov=V::from_source(&s,&r,&[0,1],&[0],c).unwrap();let oe=E::from_source(&s,&r,&[0,1,2],&[0,0],c).unwrap();
 let mut qv=owner::<u64>(1);let mut qe=owner::<u64>(2);let mut bits=owner::<u8>(1);let mut vq=qv.loan();let mut eq=qe.loan();
 let vm=check_permutation(s.vertex_domain(),s.vertex_domain(),&[0],&mut vq,bits.loan(),c).unwrap();let em=check_permutation(s.edge_domain(),s.edge_domain(),&[1,0],&mut eq,bits.loan(),c).unwrap();assert_eq!(check(&s,&s,&vm,&em,&r,&ov,&ov,&oe,&oe,c),Ok(()));
}
#[test]fn origins_public_checker_257th_vertex_and_edge_occurrence_is_checked(){
 for edge in [false,true]{let c=CancellationToken::empty();let s=DirectedGraphSource::new(1,&[0],&[0],c).unwrap();let r=Domain::<OriginalSourceKind>::new(2);let values=[0;257];let mut bad=values;bad[256]=1;
 let ov=V::from_source(&s,&r,&[0,257],&values,c).unwrap();let nv=V::from_source(&s,&r,&[0,257],if edge{&values}else{&bad},c).unwrap();let oe=E::from_source(&s,&r,&[0,257],&values,c).unwrap();let ne=E::from_source(&s,&r,&[0,257],if edge{&bad}else{&values},c).unwrap();
 let mut qv=owner::<u64>(1);let mut qe=owner::<u64>(1);let mut bits=owner::<u8>(1);let mut vq=qv.loan();let mut eq=qe.loan();let vm=check_permutation(s.vertex_domain(),s.vertex_domain(),&[0],&mut vq,bits.loan(),c).unwrap();let em=check_permutation(s.edge_domain(),s.edge_domain(),&[0],&mut eq,bits.loan(),c).unwrap();assert_eq!(check(&s,&s,&vm,&em,&r,&ov,&nv,&oe,&ne,c).unwrap_err().code,ErrorCode::CandidateRejected);
 }
}
