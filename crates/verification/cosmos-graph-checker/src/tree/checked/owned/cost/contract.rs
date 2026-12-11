//! 联合检查、共享与Reader逐父独立u128参考，不从生产项表生成期望。
extern crate std;
use core::{mem::size_of,marker::PhantomData};
use cosmos_foundation::{CancellationToken as T,Error,ErrorCode,Result as R};
use cosmos_graph_schema::{OwnedSourceTreeLayout as L,OwnedSourceTreeCandidateView as V,SourceTreeCandidateView as V0};
use cosmos_index::{U64KeySource,Position,u64_schema_support_costs};
use cosmos_memory::{Building,Frozen,SharedBuffer,shared_control_layout_control_cost,shared_query_planning_control_cost};
use cosmos_runtime::{BudgetedBuffer,PreparedResult,shared_result_query_planning_control_cost};
use super::super::{CheckedOwnedSourceTree,PreparedOwnedSourceTree,OwnedSourceTreeResult,OwnedSourceTreeReader,OwnedSourceTreeNodePosition,OwnedSourceTreeNodeKind};
use super::{check_frames as c,publish_frames as p,read_frames as d,parent,support,query,arithmetic::{sum,maximum}};
struct K;
type Src=U64KeySource<'static,K>;type View=V<'static,'static,'static,K>;type Old=V0<'static,'static,'static,K>;
type F=BudgetedBuffer<'static,u64,Frozen>;type B8=BudgetedBuffer<'static,u8,Building>;
type C=CheckedOwnedSourceTree<'static,'static,'static,K>;type P=PreparedOwnedSourceTree<'static,K>;type G=OwnedSourceTreeResult<K>;
type RR=OwnedSourceTreeReader<'static,K>;type NP=OwnedSourceTreeNodePosition<'static,'static,K>;type NK=OwnedSourceTreeNodeKind<'static,'static,K>;
type Pos=Position<'static,K>;type SB=SharedBuffer<u64>;type RP=PreparedResult<'static,u64>;type M=PhantomData<fn(K)->K>;
type CR=core::result::Result<C,(Error,F)>;type PR=core::result::Result<P,(Error,C)>;type RPR=core::result::Result<RP,(Error,F)>;
type RFR=core::result::Result<SB,(Error,RP)>;type GFR=core::result::Result<G,(Error,P)>;
type A=&'static[u64];type Parts=(L,A,A);
fn s<X>()->u128{size_of::<X>() as u128}
fn q(r:u128)->u128{2*s::<Error>()+3*s::<R<u64>>()+(r+2)*s::<u64>()+s::<Option<u64>>()}
fn combine(r:u128)->u128{(r+3)*s::<u64>()+s::<bool>()+s::<Option<u64>>()+2*s::<R<u64>>()+2*s::<Error>()}
fn compare(actual:&[Option<u64>],expected:&[u128])->u128{
 for(i,(a,e))in actual.iter().zip(expected).enumerate(){assert_eq!(a.unwrap() as u128,*e,"完整父[{i}]");}
 assert_eq!(actual.len(),expected.len());expected.iter().sum()
}

#[test]
fn independent_joint_check_frames_and_actual_quote(){
 let verify=s::<&Src>()+s::<&F>()+s::<&mut B8>()+s::<T<'_>>()+s::<A>()+s::<R<View>>()+s::<View>()+s::<&View>()+s::<R<()>>()
  +s::<R<Old>>()+s::<Old>()+s::<&Old>()+s::<R<()>>()+s::<R<()>>()+2*s::<Error>();
 let keys=s::<&Src>()+s::<&View>()+s::<T<'_>>()+s::<R<()>>()+s::<u64>()+s::<Option<usize>>()+s::<usize>()+s::<usize>()+s::<usize>()
  +s::<&mut usize>()+s::<R<bool>>()+s::<bool>()+s::<R<()>>()+2*s::<Error>();
 let step=s::<&Src>()+s::<&View>()+s::<usize>()+s::<&mut usize>()+s::<T<'_>>()+s::<R<()>>()+4*s::<usize>()+5*s::<bool>()
  +s::<R<u64>>()+s::<u64>()+s::<R<Pos>>()+s::<Pos>()+s::<R<u64>>()+s::<u64>()+s::<R<u64>>()+s::<u64>()+s::<R<bool>>()+2*s::<Error>();
 let check=s::<&Src>()+s::<F>()+s::<B8>()+s::<T<'_>>()+s::<&F>()+s::<&mut B8>()+s::<R<()>>()+s::<CR>()+s::<CR>()+2*s::<Error>();
 let finish=s::<&Src>()+s::<F>()+s::<B8>()+s::<R<()>>()+s::<T<'_>>()+s::<Error>()+s::<(Error,F)>()+s::<CR>()+s::<CR>()+2*s::<Error>();
 let handoff=s::<&Src>()+s::<F>()+s::<T<'_>>()+s::<R<()>>()+s::<Error>()+s::<(Error,F)>()+s::<C>()+s::<CR>()+2*s::<Error>();
 let drop_scratch=s::<B8>()+s::<()>();
 let expected=[verify,keys,step,check,finish,handoff,drop_scratch,q(2),combine(2)];
 let actual=[c::verify::<K>(),c::keys::<K>(),c::key_step::<K>(),c::check::<K>(),c::finish_check::<K>(),c::handoff::<K>(),c::drop_scratch(),parent::query_frame(2),parent::combine_frame(2)];
 let a=compare(&actual,&expected);assert_eq!(parent::check::<K>().unwrap() as u128,a);
 let schema=cosmos_graph_schema::owned_source_tree_schema_control_cost::<K>().unwrap();let old=crate::source_tree_checker_control_cost::<K>().unwrap();
 let scalar=u64_schema_support_costs::<K,K>().unwrap().scalar;assert!(scalar<=schema.max(old));
 let quote=query::owned_source_tree_checker_control_cost::<K>().unwrap();assert_eq!(quote as u128,a+schema.max(old) as u128);
 std::println!("07F C_C H={expected:?}; A={a}; C_S={schema}; C07C24={old}; C_C={quote}");
}

#[test]
fn independent_prepare_finish_share_frames_and_real_support(){
 let prepare=s::<C>()+s::<&Src>()+2*s::<*const Src>()+s::<bool>()+s::<Error>()+s::<(Error,C)>()+s::<&Src>()+s::<F>()+s::<RPR>()
  +s::<RP>()+s::<M>()+s::<P>()+s::<(Error,F)>()+s::<Error>()+s::<F>()+s::<C>()+s::<(Error,C)>()+s::<PR>()+2*s::<Error>();
 let finish=s::<P>()+s::<T<'_>>()+s::<R<()>>()+s::<Error>()+s::<(Error,P)>()+s::<RP>()+s::<M>()+s::<RFR>()+s::<SB>()+s::<G>()
  +s::<(Error,RP)>()+s::<Error>()+s::<RP>()+s::<P>()+s::<(Error,P)>()+s::<GFR>()+2*s::<Error>();
 let share=s::<&G>()+s::<&SB>()+s::<R<SB>>()+s::<SB>()+s::<M>()+s::<G>()+s::<R<G>>()+2*s::<Error>();
 let drops=[s::<C>()+s::<()>(),s::<P>()+s::<()>(),s::<G>()+s::<()>()];
 let expected=[prepare,finish,share,drops[0],drops[1],drops[2],q(1),combine(1)];
 let actual=[p::prepare::<K>(),p::finish::<K>(),p::share::<K>(),p::drop_checked::<K>(),p::drop_prepared::<K>(),p::drop_result::<K>(),parent::query_frame(1),parent::combine_frame(1)];
 let a=compare(&actual,&expected);assert_eq!(parent::result::<K>().unwrap() as u128,a);
 let sc=u64_schema_support_costs::<K,K>().unwrap();
 let planning=shared_result_query_planning_control_cost(Some(sc.two_buffer_cost_query)).unwrap();let layout=shared_control_layout_control_cost::<u64>().unwrap();
 let pointer=(2*s::<*const Src>()+s::<bool>()) as u64;
 let k=sc.scalar.max(sc.two_buffer_cost_query).max(planning).max(layout).max(pointer);assert_eq!(support::result::<K>(),Some(k));
 let runtime=cosmos_runtime::shared_result_control_cost::<u64>().unwrap();let quote=query::owned_source_tree_result_control_cost::<K>().unwrap();
 assert_eq!(quote as u128,a+runtime.max(k) as u128);std::println!("07F C_R H={expected:?}; A={a}; K_R={k}; E03D={runtime}; C_R={quote}");
}

#[test]
fn independent_reader_frames_standard_support_and_quote(){
 let reader=s::<&G>()+s::<&SB>()+s::<A>()+s::<T<'_>>()+s::<R<Parts>>()+s::<Parts>()+s::<L>()+s::<A>()+s::<A>()
  +s::<R<Src>>()+s::<Src>()+s::<RR>()+s::<R<RR>>()+s::<Error>()+s::<Error>()+2*s::<Error>();
 let view=s::<&RR>()+s::<&Src>()+s::<A>()+s::<T<'_>>()+s::<R<Old>>()+s::<Old>()+s::<Error>()+s::<R<Old>>()+2*s::<Error>();
 let source_count=s::<&RR>()+s::<&Src>()+s::<u64>();
 let source_position=s::<&RR>()+s::<u64>()+s::<&Src>()+s::<R<Pos>>()+2*s::<Error>();
 let read_source=s::<&RR>()+s::<Pos>()+s::<&Src>()+s::<R<u64>>()+2*s::<Error>();
 let count=s::<&RR>()+s::<R<Old>>()+s::<Old>()+s::<&Old>()+s::<usize>()+s::<R<usize>>()+2*s::<Error>();
 let position=s::<&RR>()+s::<usize>()+s::<R<usize>>()+s::<usize>()+s::<bool>()+s::<NP>()+s::<R<NP>>()+2*s::<Error>();
 let read=s::<&RR>()+s::<NP>()+2*s::<*const RR>()+2*s::<*const ()>()+s::<bool>()+s::<usize>()+s::<R<Old>>()+s::<Old>()+s::<&Old>()
  +s::<usize>()+s::<bool>()+s::<R<u64>>()+2*s::<u64>()+s::<bool>()+s::<&Src>()+s::<R<Pos>>()+s::<Pos>()
  +s::<R<usize>>()+2*s::<usize>()+2*s::<NP>()+s::<NK>()+s::<R<NK>>()+2*s::<Error>();
 let convert=s::<u64>()+s::<Option<usize>>()+s::<usize>()+s::<R<usize>>()+2*s::<Error>();
 let index=s::<NP>()+s::<usize>();let clone=s::<&NP>()+s::<NP>()+s::<NP>();let pointer=2*s::<*const ()>()+s::<bool>();
 let expected=[reader,view,source_count,source_position,read_source,count,position,read,convert,index,clone,pointer,q(2),combine(2)];
 let actual=[d::reader::<K>(),d::view::<K>(),d::source_count::<K>(),d::source_position::<K>(),d::read_source::<K>(),d::count::<K>(),d::position::<K>(),d::read::<K>(),d::convert(),d::index::<K>(),d::clone_position::<K>(),d::pointer(),parent::query_frame(2),parent::combine_frame(2)];
 let a=compare(&actual,&expected);assert_eq!(parent::read::<K>().unwrap() as u128,a);
 let sc=u64_schema_support_costs::<K,K>().unwrap();let planning=shared_query_planning_control_cost().unwrap();
 let k=sc.scalar.max(sc.two_buffer_cost_query).max(planning).max(pointer as u64);assert_eq!(support::read::<K>(),Some(k));
 let schema=cosmos_graph_schema::owned_source_tree_schema_control_cost::<K>().unwrap();let memory=cosmos_memory::shared_query_control_cost::<u64>().unwrap();
 let quote=query::owned_source_tree_read_control_cost::<K>().unwrap();assert_eq!(quote as u128,a+schema.max(memory).max(k) as u128);
 std::println!("07F C_D H={expected:?}; A={a}; K_D={k}; C_S={schema}; M64={memory}; C_D={quote}");
}

#[test]
fn strict_required_supports_unknown_and_real_final_overflow(){
 assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
 assert_eq!(maximum(&[Some(u64::MAX),None]),None);
 const SC:Option<cosmos_index::U64SchemaSupportCosts>=u64_schema_support_costs::<K,K>();
 assert_eq!(support::result_inputs(None,Some(0),Some(0),Some(0)),None);
 assert_eq!(support::result_inputs(SC,None,Some(0),Some(0)),None);assert_eq!(support::result_inputs(SC,Some(0),None,Some(0)),None);assert_eq!(support::result_inputs(SC,Some(0),Some(0),None),None);
 assert_eq!(support::read_inputs(None,Some(0),Some(0)),None);assert_eq!(support::read_inputs(SC,None,Some(0)),None);assert_eq!(support::read_inputs(SC,Some(0),None),None);
 let capacity=Err(Error::new(ErrorCode::RepresentationCapacityExceeded));
 assert_eq!(query::combine_check(0,0,u64::MAX,1),capacity);assert_eq!(query::combine_result(u64::MAX,1,0),capacity);assert_eq!(query::combine_read(0,u64::MAX,1,0),capacity);
}
