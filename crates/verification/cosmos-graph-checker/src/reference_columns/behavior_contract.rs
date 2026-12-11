extern crate std;
use cosmos_foundation::{CancellationToken as T,ErrorCode as C};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,EdgeVertexReferenceView as F,PartialVertexEdgeReferenceView as P};
use cosmos_index::{Domain,PermutationView as M,check_permutation};
use cosmos_memory::{BufferLayout as X,Building,OwnedBuffer as W};
pub(super) fn with_map<K>(old:&Domain<K>,new:&Domain<K>,p:&[u64],f:impl FnOnce(&M<'_,'_,'_,'_,K>)){
 let mut q=W::<u64,Building>::try_allocate(X::for_capacity(old.len()).unwrap()).unwrap();
 let bytes=cosmos_memory::bitmap_storage_bytes(old.len()).unwrap();let mut marks=W::<u8,Building>::try_allocate(X::for_capacity(u64::try_from(bytes).unwrap()).unwrap()).unwrap();
 let mut ql=q.loan();let map=check_permutation(old,new,p,&mut ql,marks.loan(),T::empty()).unwrap();f(&map);
}
pub(super) fn sample(f:impl FnOnce(&S<'_>,&S<'_>,&M<'_,'_,'_,'_,V>,&M<'_,'_,'_,'_,E>)){
 let old=S::new(4,&[0,0,0,2],&[0,1,1,0],T::empty()).unwrap();let new=S::new(4,&[1,1,0,1],&[3,3,1,1],T::empty()).unwrap();
 with_map(old.vertex_domain(),new.vertex_domain(),&[2,0,3,1],|v|with_map(old.edge_domain(),new.edge_domain(),&[1,2,3,0],|e|f(&old,&new,v,e)));
}



pub(super) fn verify(old:&S<'_>,new:&S<'_>,v:&M<'_,'_,'_,'_,V>,e:&M<'_,'_,'_,'_,E>,a:&[u64],marked:&[u8],b:&[u64])->cosmos_foundation::Result<()>{
 let f=F::from_source(old,&[3,2,3,1],T::empty())?;let p=P::from_source(old,&[1,0,1,1],&[1,u64::MAX,3,0],T::empty())?;
 let nf=F::from_source(new,a,T::empty())?;let np=P::from_source(new,marked,b,T::empty())?;
 super::check_directed_reference_columns_renumbering(old,new,v,e,&f,&nf,&p,&np,T::empty())
}
#[test]fn full_oracle_and_legal_mutations_rejected(){
 sample(|old,new,v,e|{
  verify(old,new,v,e,&[0,2,3,2],&[1,1,1,0],&[2,0,3,0]).unwrap();
  verify(old,new,v,e,&[0,2,3,2],&[1,1,1,0],&[2,0,3,u64::MAX]).unwrap();
  for(a,m,b)in[
   ([2,3,1,3],[1,1,1,0],[2,0,3,0]),
   // 部分只搬pV载体而不转目标；None仍以0载荷列入。
   ([0,2,3,2],[1,1,1,0],[3,1,0,0]),
   // 部分错误用qV转换E目标；全量错误用qE转换V目标。
   ([0,2,3,2],[1,1,1,0],[2,3,1,0]),
   ([1,2,0,2],[1,1,1,0],[2,0,3,0]),
   ([0,2,3,2],[1,0,1,1],[2,0,3,0]),
   ([0,2,3,2],[0,1,1,0],[2,0,3,0]),
   ([0,2,3,2],[1,1,1,1],[2,0,3,0])
  ]{assert_eq!(verify(old,new,v,e,&a,&m,&b).unwrap_err().code,C::CandidateRejected);}
 });
}
#[test]fn empty_maps_four_ends_and_all_none_precancel(){
 let t=T::empty();
 for n in [0,2]{let old=S::new(n,&[],&[],t).unwrap();let new=S::new(n,&[],&[],t).unwrap();let foreign=S::new(n,&[],&[],t).unwrap();let order=[0,1];let marked=[0,0];let old_values=[u64::MAX,u64::MAX];let new_values=[0,0];
  with_map(old.vertex_domain(),new.vertex_domain(),&order[..n as usize],|v|with_map(old.edge_domain(),new.edge_domain(),&[],|e|{
   let f=F::from_source(&old,&[],t).unwrap();let nf=F::from_source(&new,&[],t).unwrap();let p=P::from_source(&old,&marked[..n as usize],&old_values[..n as usize],t).unwrap();let np=P::from_source(&new,&marked[..n as usize],&new_values[..n as usize],t).unwrap();
   let test=|vv:&M<'_,'_,'_,'_,V>,ee:&M<'_,'_,'_,'_,E>,token:T<'_>|super::check_directed_reference_columns_renumbering(&old,&new,vv,ee,&f,&nf,&p,&np,token);
   test(v,e,t).unwrap();
   with_map(foreign.vertex_domain(),new.vertex_domain(),&order[..n as usize],|bad|assert_eq!(test(bad,e,t).unwrap_err().code,C::ContractMismatch));
   with_map(old.vertex_domain(),foreign.vertex_domain(),&order[..n as usize],|bad|assert_eq!(test(bad,e,t).unwrap_err().code,C::ContractMismatch));
   with_map(foreign.edge_domain(),new.edge_domain(),&[],|bad|assert_eq!(test(v,bad,t).unwrap_err().code,C::ContractMismatch));
   with_map(old.edge_domain(),foreign.edge_domain(),&[],|bad|assert_eq!(test(v,bad,t).unwrap_err().code,C::ContractMismatch));
   let state=cosmos_foundation::CancellationState::new();state.request_cancel();assert_eq!(test(v,e,state.token()).unwrap_err().code,C::Cancelled);
  }));
 }
}
#[test]fn map_four_ends_and_four_view_identities(){
 sample(|old,new,v,e|{
  let other=S::new(4,&[0,0,0,2],&[0,1,1,0],T::empty()).unwrap();
  let f=F::from_source(old,&[3,2,3,1],T::empty()).unwrap();let nf=F::from_source(new,&[0,2,3,2],T::empty()).unwrap();
  let p=P::from_source(old,&[1,0,1,1],&[1,u64::MAX,3,0],T::empty()).unwrap();let np=P::from_source(new,&[1,1,1,0],&[2,0,3,0],T::empty()).unwrap();
  let ff=F::from_source(&other,&[0,0,0,0],T::empty()).unwrap();let fp=P::from_source(&other,&[0,0,0,0],&[u64::MAX;4],T::empty()).unwrap();
  for case in 0..4{let r=super::check_directed_reference_columns_renumbering(old,new,v,e,if case==0{&ff}else{&f},if case==1{&ff}else{&nf},if case==2{&fp}else{&p},if case==3{&fp}else{&np},T::empty());assert_eq!(r.unwrap_err().code,C::ContractMismatch);}
  with_map(other.vertex_domain(),new.vertex_domain(),&[2,0,3,1],|bad|assert_eq!(verify(old,new,bad,e,&[0,2,3,2],&[1,1,1,0],&[2,0,3,0]).unwrap_err().code,C::ContractMismatch));
  with_map(old.vertex_domain(),other.vertex_domain(),&[2,0,3,1],|bad|assert_eq!(verify(old,new,bad,e,&[0,2,3,2],&[1,1,1,0],&[2,0,3,0]).unwrap_err().code,C::ContractMismatch));
  with_map(other.edge_domain(),new.edge_domain(),&[1,2,3,0],|bad|assert_eq!(verify(old,new,v,bad,&[0,2,3,2],&[1,1,1,0],&[2,0,3,0]).unwrap_err().code,C::ContractMismatch));
  with_map(old.edge_domain(),other.edge_domain(),&[1,2,3,0],|bad|assert_eq!(verify(old,new,v,bad,&[0,2,3,2],&[1,1,1,0],&[2,0,3,0]).unwrap_err().code,C::ContractMismatch));
 });
}
#[test]fn references_correct_but_endpoint_wrong_is_rejected_by_real_09b(){
 sample(|old,_new,_v,_e|{let bad=S::new(4,&[1,1,0,1],&[0,3,1,1],T::empty()).unwrap();
 with_map(old.vertex_domain(),bad.vertex_domain(),&[2,0,3,1],|v|with_map(old.edge_domain(),bad.edge_domain(),&[1,2,3,0],|e|{
  assert_eq!(verify(old,&bad,v,e,&[0,2,3,2],&[1,1,1,0],&[2,0,3,0]).unwrap_err().code,C::CandidateRejected);
 }));});
}
#[test]fn empty_and_all_none_keep_identity_and_self_automorphism_passes(){
 for n in [0,2]{let a=S::new(n,&[],&[],T::empty()).unwrap();let b=S::new(n,&[],&[],T::empty()).unwrap();let porder=[0,1];let markers=[0,0];let payload=[u64::MAX,u64::MAX];
 with_map(a.vertex_domain(),a.vertex_domain(),&porder[..n as usize],|v|with_map(a.edge_domain(),a.edge_domain(),&[],|e|{
  let f=F::from_source(&a,&[],T::empty()).unwrap();let p=P::from_source(&a,&markers[..n as usize],&payload[..n as usize],T::empty()).unwrap();
  let ff=F::from_source(&b,&[],T::empty()).unwrap();let fp=P::from_source(&b,&markers[..n as usize],&payload[..n as usize],T::empty()).unwrap();
  super::check_directed_reference_columns_renumbering(&a,&a,v,e,&f,&f,&p,&p,T::empty()).unwrap();
  assert_eq!(super::check_directed_reference_columns_renumbering(&a,&a,v,e,&ff,&f,&p,&p,T::empty()).unwrap_err().code,C::ContractMismatch);
  assert_eq!(super::check_directed_reference_columns_renumbering(&a,&a,v,e,&f,&f,&fp,&p,T::empty()).unwrap_err().code,C::ContractMismatch);
  assert_eq!(super::check_directed_reference_columns_renumbering(&a,&a,v,e,&f,&ff,&p,&p,T::empty()).unwrap_err().code,C::ContractMismatch);
  assert_eq!(super::check_directed_reference_columns_renumbering(&a,&a,v,e,&f,&f,&p,&fp,T::empty()).unwrap_err().code,C::ContractMismatch);
 }));
 }
}
#[test]fn public_257th_full_and_partial_errors_are_not_skipped(){
 let t=T::empty();let src=[0_u64;257];let dst=[0_u64;257];let p_e:std::vec::Vec<u64>=(0..257).collect();
 let graph=S::new(2,&src,&dst,t).unwrap();let values=[0_u64;257];let mut wrong=values;wrong[256]=1;
 with_map(graph.vertex_domain(),graph.vertex_domain(),&[0,1],|v|with_map(graph.edge_domain(),graph.edge_domain(),&p_e,|e|{
  let f=F::from_source(&graph,&values,t).unwrap();let nf=F::from_source(&graph,&wrong,t).unwrap();let p=P::from_source(&graph,&[0,0],&[u64::MAX;2],t).unwrap();
  assert_eq!(super::check_directed_reference_columns_renumbering(&graph,&graph,v,e,&f,&nf,&p,&p,t).unwrap_err().code,C::CandidateRejected);
 }));
 let graph=S::new(257,&[0,0],&[0,0],t).unwrap();let pv:std::vec::Vec<u64>=(0..257).collect();let vals=[0_u64;257];let mut bad=vals;bad[256]=1;let marks=[1_u8;257];
 with_map(graph.vertex_domain(),graph.vertex_domain(),&pv,|v|with_map(graph.edge_domain(),graph.edge_domain(),&[0,1],|e|{
  let f=F::from_source(&graph,&[0,0],t).unwrap();let p=P::from_source(&graph,&marks,&vals,t).unwrap();let np=P::from_source(&graph,&marks,&bad,t).unwrap();
  assert_eq!(super::check_directed_reference_columns_renumbering(&graph,&graph,v,e,&f,&f,&p,&np,t).unwrap_err().code,C::CandidateRejected);
 }));
}
