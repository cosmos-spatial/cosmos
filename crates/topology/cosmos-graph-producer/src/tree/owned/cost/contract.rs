//! 复制父的独立参数/局部/返回u128展开，不消费生产项表作为期望。
extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken as T,Error,ErrorCode,Result as R};
use cosmos_graph_schema::{OwnedSourceTreeLayout as L,SourceTreeCandidateView as V};
use cosmos_index::{U64KeySource,Position};
use cosmos_memory::LoanBuffer;
use super::{frames as h,parent,query,arithmetic::{sum,maximum}};
struct K;type Src=U64KeySource<'static,K>;type View=V<'static,'static,'static,K>;type Loan=LoanBuffer<'static,u64>;type P=Position<'static,K>;
fn s<X>()->u128{size_of::<X>() as u128}
#[test]
fn independent_copy_frames_real_children_and_quote(){
 let parameters=s::<&Src>()+s::<&View>()+s::<&mut Loan>()+s::<T<'_>>();
 let build=parameters+s::<R<()>>()+s::<u64>()+s::<R<L>>()+s::<L>()+s::<&L>()+3*s::<usize>()+s::<bool>()+s::<R<()>>()+2*s::<Error>();
 let loop_frame=parameters+2*s::<usize>()+s::<R<bool>>()+s::<bool>()+s::<R<()>>()+2*s::<Error>();
 let step=parameters+2*s::<usize>()+s::<R<()>>()+4*s::<usize>()+4*s::<bool>()+s::<R<u64>>()+s::<u64>()+s::<R<()>>()+s::<R<bool>>()+2*s::<Error>();
 let word=s::<&Src>()+s::<&View>()+2*s::<usize>()+4*s::<bool>()+2*s::<u64>()+4*s::<usize>()+s::<R<u64>>()+s::<R<P>>()+s::<P>()+s::<R<u64>>()+2*s::<Error>();
 let q=2*s::<Error>()+3*s::<R<u64>>()+4*s::<u64>()+s::<Option<u64>>();
 let combine=5*s::<u64>()+s::<bool>()+s::<Option<u64>>()+2*s::<R<u64>>()+2*s::<Error>();
 let expected=[build,loop_frame,step,word,q,combine];
 let actual=[h::build::<K>(),h::emit_loop::<K>(),h::emit_step::<K>(),h::word::<K>(),parent::query_frame(),parent::combine_frame()];
 for(i,(a,e))in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.unwrap() as u128,e,"copy H[{i}]");}
 let a:u128=expected.into_iter().sum();assert_eq!(parent::compute::<K>().unwrap() as u128,a);
 let schema=cosmos_graph_schema::owned_source_tree_schema_control_cost::<K>().unwrap();let old=crate::source_tree_producer_control_cost::<K>().unwrap();
 let scalar=cosmos_index::u64_schema_support_costs::<K,K>().unwrap().scalar;
 assert!(scalar<=schema.max(old));let quote=query::owned_source_tree_producer_control_cost::<K>().unwrap();
 assert_eq!(quote as u128,a+schema.max(old) as u128);std::println!("07F C_P H={expected:?}; A={a}; C_S={schema}; old={old}; C_P={quote}");
}
#[test]
fn strict_non_dominant_unknown_and_actual_combine_overflow(){
 assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
 assert_eq!(maximum(&[Some(u64::MAX),None]),None);assert_eq!(query::combine(1,2,3,4),Ok(7));
 assert_eq!(query::combine(1,0,u64::MAX,0),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
}
