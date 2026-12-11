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
pub(super) fn wide(n:u64)->W<u64,Building>{W::try_allocate(X::for_capacity(n).unwrap()).unwrap()}
pub(super) fn narrow(n:u64)->W<u8,Building>{W::try_allocate(X::for_capacity(n).unwrap()).unwrap()}

#[test]fn handwritten_oracle_and_success_rebuilds_nonempty_prefixes(){
 sample(|old,new,v,e|{
  let f=F::from_source(old,&[3,2,3,1],T::empty()).unwrap();let p=P::from_source(old,&[1,0,1,1],&[1,u64::MAX,3,0],T::empty()).unwrap();
  let mut a=narrow(4);let mut b=wide(4);let mut c=wide(4);let mut al=a.loan();let mut bl=b.loan();let mut cl=c.loan();al.append(1).unwrap();bl.append(3).unwrap();cl.append(3).unwrap();
  super::build_directed_reference_columns(old,new,v,e,&f,&p,&mut al,&mut bl,&mut cl,T::empty()).unwrap();
  assert_eq!(al.as_slice(),&[1,1,1,0]);assert_eq!(bl.as_slice(),&[2,0,3,0]);assert_eq!(cl.as_slice(),&[0,2,3,2]);assert_eq!((al.len(),bl.len(),cl.len()),(4,4,4));
 });
}
#[test]fn each_short_capacity_preserves_all_existing_prefixes(){
 sample(|old,new,v,e|{
  let f=F::from_source(old,&[3,2,3,1],T::empty()).unwrap();let p=P::from_source(old,&[1,0,1,1],&[1,u64::MAX,3,0],T::empty()).unwrap();
  for case in 0..3{let mut a=narrow(if case==0{3}else{4});let mut b=wide(if case==1{3}else{4});let mut c=wide(if case==2{3}else{4});let mut al=a.loan();let mut bl=b.loan();let mut cl=c.loan();al.append(1).unwrap();bl.append(2).unwrap();cl.append(3).unwrap();
   assert_eq!(super::build_directed_reference_columns(old,new,v,e,&f,&p,&mut al,&mut bl,&mut cl,T::empty()).unwrap_err().code,C::RepresentationCapacityExceeded);
   assert_eq!(al.as_slice(),&[1]);assert_eq!(bl.as_slice(),&[2]);assert_eq!(cl.as_slice(),&[3]);
  }
 });
}
#[test]fn all_map_ends_and_both_old_views_reject_before_writes(){
 sample(|old,new,v,e|{
  let foreign=S::new(4,&[0,0,0,2],&[0,1,1,0],T::empty()).unwrap();let f=F::from_source(old,&[3,2,3,1],T::empty()).unwrap();let p=P::from_source(old,&[1,0,1,1],&[1,u64::MAX,3,0],T::empty()).unwrap();
  let ff=F::from_source(&foreign,&[3,2,3,1],T::empty()).unwrap();let fp=P::from_source(&foreign,&[1,0,1,1],&[1,u64::MAX,3,0],T::empty()).unwrap();
  let test=|vv:&M<'_,'_,'_,'_,V>,ee:&M<'_,'_,'_,'_,E>,fv:&F<'_,'_,'_>,pv:&P<'_,'_,'_,'_>|{let mut a=narrow(4);let mut b=wide(4);let mut c=wide(4);let mut al=a.loan();let mut bl=b.loan();let mut cl=c.loan();al.append(1).unwrap();bl.append(2).unwrap();cl.append(3).unwrap();
   assert_eq!(super::build_directed_reference_columns(old,new,vv,ee,fv,pv,&mut al,&mut bl,&mut cl,T::empty()).unwrap_err().code,C::ContractMismatch);assert_eq!((al.as_slice(),bl.as_slice(),cl.as_slice()),(&[1][..],&[2][..],&[3][..]));};
  test(v,e,&ff,&p);test(v,e,&f,&fp);
  with_map(foreign.vertex_domain(),new.vertex_domain(),&[2,0,3,1],|bad|test(bad,e,&f,&p));with_map(old.vertex_domain(),foreign.vertex_domain(),&[2,0,3,1],|bad|test(bad,e,&f,&p));
  with_map(foreign.edge_domain(),new.edge_domain(),&[1,2,3,0],|bad|test(v,bad,&f,&p));with_map(old.edge_domain(),foreign.edge_domain(),&[1,2,3,0],|bad|test(v,bad,&f,&p));
 });
}
#[test]fn empty_success_clears_prefixes_and_empty_maps_or_none_keep_identity(){
 let t=T::empty();let a=S::new(0,&[],&[],t).unwrap();let b=S::new(0,&[],&[],t).unwrap();let foreign=S::new(0,&[],&[],t).unwrap();
 with_map(a.vertex_domain(),b.vertex_domain(),&[],|v|with_map(a.edge_domain(),b.edge_domain(),&[],|e|{
  let f=F::from_source(&a,&[],t).unwrap();let p=P::from_source(&a,&[],&[],t).unwrap();let wrong=F::from_source(&foreign,&[],t).unwrap();
  let mut x=narrow(1);let mut y=wide(1);let mut z=wide(1);let mut xl=x.loan();let mut yl=y.loan();let mut zl=z.loan();xl.append(1).unwrap();yl.append(0).unwrap();zl.append(0).unwrap();
  assert_eq!(super::build_directed_reference_columns(&a,&b,v,e,&wrong,&p,&mut xl,&mut yl,&mut zl,t).unwrap_err().code,C::ContractMismatch);assert_eq!((xl.len(),yl.len(),zl.len()),(1,1,1));
  super::build_directed_reference_columns(&a,&b,v,e,&f,&p,&mut xl,&mut yl,&mut zl,t).unwrap();assert_eq!((xl.len(),yl.len(),zl.len()),(0,0,0));
 }));
 let a=S::new(1,&[],&[],t).unwrap();let b=S::new(1,&[],&[],t).unwrap();let c=S::new(1,&[],&[],t).unwrap();
 with_map(a.vertex_domain(),b.vertex_domain(),&[0],|v|with_map(a.edge_domain(),b.edge_domain(),&[],|e|{
  let f=F::from_source(&a,&[],t).unwrap();let p=P::from_source(&a,&[0],&[u64::MAX],t).unwrap();let wrong=P::from_source(&c,&[0],&[0],t).unwrap();let mut x=narrow(1);let mut y=wide(1);let mut z=wide(0);let mut xl=x.loan();let mut yl=y.loan();let mut zl=z.loan();
  assert_eq!(super::build_directed_reference_columns(&a,&b,v,e,&f,&wrong,&mut xl,&mut yl,&mut zl,t).unwrap_err().code,C::ContractMismatch);
  super::build_directed_reference_columns(&a,&b,v,e,&f,&p,&mut xl,&mut yl,&mut zl,t).unwrap();assert_eq!(xl.as_slice(),&[0]);assert_eq!(yl.as_slice(),&[0]);
 }));
}
#[test]fn empty_maps_four_ends_old_partial_and_precancel_keep_prefixes(){
 let t=T::empty();let old=S::new(0,&[],&[],t).unwrap();let new=S::new(0,&[],&[],t).unwrap();let foreign=S::new(0,&[],&[],t).unwrap();
 with_map(old.vertex_domain(),new.vertex_domain(),&[],|v|with_map(old.edge_domain(),new.edge_domain(),&[],|e|{
  let f=F::from_source(&old,&[],t).unwrap();let p=P::from_source(&old,&[],&[],t).unwrap();let wrong=P::from_source(&foreign,&[],&[],t).unwrap();
  let mut a=narrow(1);let mut b=wide(1);let mut c=wide(1);let mut al=a.loan();let mut bl=b.loan();let mut cl=c.loan();al.append(1).unwrap();bl.append(2).unwrap();cl.append(3).unwrap();
  let mut reject=|vv:&M<'_,'_,'_,'_,V>,ee:&M<'_,'_,'_,'_,E>,partial:&P<'_,'_,'_,'_>,token:T<'_>,expected:C|{
   assert_eq!(super::build_directed_reference_columns(&old,&new,vv,ee,&f,partial,&mut al,&mut bl,&mut cl,token).unwrap_err().code,expected);
   assert_eq!((al.as_slice(),bl.as_slice(),cl.as_slice()),(&[1][..],&[2][..],&[3][..]));
  };
  reject(v,e,&wrong,t,C::ContractMismatch);
  with_map(foreign.vertex_domain(),new.vertex_domain(),&[],|bad|reject(bad,e,&p,t,C::ContractMismatch));
  with_map(old.vertex_domain(),foreign.vertex_domain(),&[],|bad|reject(bad,e,&p,t,C::ContractMismatch));
  with_map(foreign.edge_domain(),new.edge_domain(),&[],|bad|reject(v,bad,&p,t,C::ContractMismatch));
  with_map(old.edge_domain(),foreign.edge_domain(),&[],|bad|reject(v,bad,&p,t,C::ContractMismatch));
  let state=cosmos_foundation::CancellationState::new();state.request_cancel();reject(v,e,&p,state.token(),C::Cancelled);
 }));
}
