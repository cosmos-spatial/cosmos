//! 按参数、源码局部和返回独立展开u128；期望不调用生产父表。
extern crate std;
use core::{mem::size_of,ops::{Range,RangeFrom}};
use cosmos_foundation::{CancellationToken as T,Error,ErrorCode,Result as R};
use cosmos_index::U64KeySource;
use cosmos_memory::BufferLayout;
use crate::{OwnedSourceTreeLayout as L,OwnedSourceTreeCandidateView as V,SourceTreeLayout as L0,SourceTreeCandidateView as V0};
use super::{frames as h,parent,standard,query,arithmetic::{sum,maximum}};
struct K;
type Src=U64KeySource<'static,K>;
type View=V<'static,'static,'static,K>;
type Old=V0<'static,'static,'static,K>;
type A=&'static [u64];
type X=BufferLayout<u64>;
type Parts=(L,A,A);
fn s<X>()->u128{size_of::<X>() as u128}

#[test]
fn independent_complete_frames_standard_chains_and_quote(){
 let layout=s::<u64>()+s::<R<L0>>()+s::<L0>()+s::<&L0>()+s::<usize>()+s::<R<u64>>()+s::<u64>()
   +s::<R<u64>>()+s::<u64>()+s::<u64>()+s::<R<X>>()+s::<X>()+s::<R<usize>>()+s::<usize>()+s::<L>()+s::<R<L>>()+2*s::<Error>();
 let header=s::<A>()+s::<usize>()+s::<Option<&u64>>()+s::<u64>()+s::<R<u64>>()+2*s::<Error>();
 let decode=s::<A>()+s::<T<'_>>()+s::<R<()>>()+s::<R<u64>>()+s::<u64>()+s::<R<L>>()+s::<L>()+s::<&L>()
   +3*s::<usize>()+s::<bool>()+s::<Range<usize>>()+s::<Option<A>>()+s::<A>()+s::<A>()
   +s::<RangeFrom<usize>>()+s::<Option<A>>()+s::<A>()+s::<A>()+s::<Parts>()+s::<R<Parts>>()+2*s::<Error>();
 let view=s::<&Src>()+s::<A>()+s::<T<'_>>()+s::<R<Parts>>()+s::<Parts>()+s::<L>()+s::<A>()+s::<A>()
   +s::<u64>()+s::<usize>()+s::<R<u64>>()+s::<u64>()+s::<bool>()+s::<View>()+s::<R<View>>()+2*s::<Error>();
 let check=s::<&View>()+s::<&Src>()+2*s::<*const Src>()+s::<bool>()+s::<R<()>>()+2*s::<Error>();
 let key=s::<&View>()+s::<usize>()+3*s::<usize>()+s::<bool>()+s::<A>()+s::<R<u64>>()+2*s::<Error>();
 let tree=s::<&View>()+s::<T<'_>>()+s::<usize>()+s::<A>()+s::<RangeFrom<usize>>()+s::<Option<A>>()
   +s::<A>()+s::<A>()+s::<R<Old>>()+2*s::<Error>();
 let getters=[s::<&L>()+s::<usize>(),s::<&L>()+s::<&X>()+s::<usize>(),s::<&L>()+s::<X>()];
 let pointer=2*s::<*const Src>()+s::<bool>();
 let q=2*s::<Error>()+3*s::<R<u64>>()+3*s::<u64>()+s::<Option<u64>>();
 let combine=4*s::<u64>()+s::<bool>()+s::<Option<u64>>()+2*s::<R<u64>>()+2*s::<Error>();
 let expected=[layout,header,decode,view,check,key,tree,getters[0],getters[1],getters[2],pointer,q,combine];
 let actual=[h::layout_new(),h::read_header(),h::decode(),h::view_new::<K>(),h::check_source::<K>(),h::key_value::<K>(),h::tree_view::<K>(),h::tree_start(),h::element_count(),h::allocation(),h::pointer::<K>(),parent::query_frame(),parent::combine_frame()];
 for(i,(a,e))in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.unwrap() as u128,e,"schema H[{i}]");}
 let a:u128=expected.into_iter().sum();assert_eq!(parent::compute::<K>().unwrap() as u128,a);
 type U=usize;type P=*const[u64];type Ptr=*const u64;
 let metadata_intr=s::<P>()+s::<U>();let metadata=s::<P>()+s::<U>()+metadata_intr;
 let len=s::<A>()+s::<P>()+s::<U>()+metadata;
 let intr=s::<A>()+s::<U>()+s::<&u64>();
 let index=2*s::<U>()+s::<A>()+s::<bool>()+s::<&u64>()+s::<Option<&u64>>()+len.max(intr);
 let element=s::<A>()+s::<U>()+s::<Option<&u64>>()+index;
 let sub=3*s::<U>()+s::<bool>()+s::<Option<U>>()+3*s::<U>();
 let offset=2*s::<Ptr>()+s::<U>();let aggregate=s::<Ptr>()+s::<U>()+s::<P>();
 let offset_len=2*s::<P>()+2*s::<U>()+2*s::<Ptr>()+offset.max(aggregate);
 let range=s::<Range<U>>()+2*s::<A>()+s::<Option<U>>()+2*s::<U>()+2*s::<bool>()+2*s::<P>()+s::<Option<A>>()+sub.max(len).max(offset_len);
 let slice_range=s::<A>()+s::<Range<U>>()+s::<Option<A>>()+range;
 let from=s::<RangeFrom<U>>()+2*s::<A>()+s::<U>()+s::<Range<U>>()+s::<Option<A>>()+len.max(range);
 let slice_from=s::<A>()+s::<RangeFrom<U>>()+s::<Option<A>>()+from;
 let standards=[metadata_intr,metadata,len,intr,index,element,sub,offset,aggregate,offset_len,range,slice_range,slice_from];
 for(i,(actual,expected))in standard::chains().into_iter().zip(standards).enumerate(){assert_eq!(actual.unwrap() as u128,expected,"标准链[{i}]");}
 let standard=*standards.iter().max().unwrap();assert_eq!(standard::quote().unwrap() as u128,standard);
 let old=crate::source_tree_schema_control_cost::<K>().unwrap() as u128;
 let quote=query::owned_source_tree_schema_control_cost::<K>().unwrap();assert_eq!(quote as u128,a+old.max(standard));
 std::println!("07F C_S H={expected:?}; A={a}; standard={standard}; old={old}; C_S={quote}");
}
#[test]
fn strict_unknown_zero_unknown_and_actual_final_overflow(){
 assert_eq!(sum(&[(1,Some(u64::MAX)),(1,None)]),None);assert_eq!(sum(&[(0,None)]),None);
 assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
 assert_eq!(maximum(&[Some(u64::MAX),None]),None);
 assert_eq!(query::combine(1,2,3),Ok(5));
 assert_eq!(query::combine(u64::MAX,1,0),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
 assert_eq!(query::combine(0,u64::MAX,1),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
}
