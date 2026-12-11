//! 固定三键独立寿命宿主九父，完整句柄/结果/位置/返回均计量。
extern crate std;
use cosmos_foundation::{Error,ErrorCode,Result as R};
use cosmos_runtime::{ResourceLedger as LD,LedgerSnapshot as J};
use cosmos_memory::{BufferLayout,SharedControlLayout};
use cosmos_graph_schema::OwnedSourceTreeLayout as L;
use super::super::types::{LifetimeKind,ReadPlan,ReadOutcome,Words};

type G=cosmos_graph_checker::OwnedSourceTreeResult<LifetimeKind>;type RR<'a>=cosmos_graph_checker::OwnedSourceTreeReader<'a,LifetimeKind>;type P<'a>=cosmos_index::Position<'a,LifetimeKind>;
type BL=BufferLayout<u64>;type CL=SharedControlLayout<u64>;

fn z<T>()->u128{core::mem::size_of::<T>()as u128}
fn wide(v:&[(u128,u128)])->u128{v.iter().try_fold(0_u128,|a,(k,b)|a.checked_add(k.checked_mul(*b)?)).unwrap()}
fn known(v:Option<u64>)->u128{v.unwrap()as u128}
#[test]
fn complete_lifetime_cost_and_strict_sources(){
 let expected=[wide(&[(3,z::<u64>()),(1,z::<R<L>>()),(2,z::<L>()),(1,z::<Error>()),(1,z::<&L>()),(1,z::<BL>()),(1,z::<&BL>()),(1,z::<R<CL>>()),(2,z::<CL>()),(1,z::<Error>()),(1,z::<&CL>()),(3,z::<R<u64>>()),(6,z::<u64>()),(3,z::<Error>()),(1,z::<ReadPlan>()),(1,z::<R<ReadPlan>>())]),
wide(&[(2,z::<u64>()),(3,z::<R<u64>>()),(6,z::<u64>()),(3,z::<Error>()),(1,z::<bool>()),(2,z::<R<u64>>())]),
wide(&[(1,z::<G>()),(1,z::<ReadPlan>()),(4,z::<u64>()),(1,z::<R<LD>>()),(2,z::<LD>()),(1,z::<&LD>()),(1,z::<R<Words>>()),(2,z::<R<ReadOutcome>>()),(1,z::<Error>()),(1,z::<()>())]),
wide(&[(2,z::<G>()),(2,z::<&G>()),(1,z::<R<G>>()),(2,z::<R<Words>>()),(1,z::<Error>()),(3,z::<()>())]),
wide(&[(1,z::<&G>()),(1,z::<R<RR<'_>>>()),(2,z::<RR<'_>>()),(1,z::<Error>()),(1,z::<&RR<'_>>()),(1,z::<u64>()),(1,z::<bool>()),(1,z::<ErrorCode>()),(1,z::<Error>()),(3,z::<R<u64>>()),(6,z::<u64>()),(3,z::<Error>()),(1,z::<Words>()),(1,z::<R<Words>>())]),
wide(&[(1,z::<&RR<'_>>()),(1,z::<u64>()),(1,z::<R<P<'_>>>()),(2,z::<P<'_>>()),(1,z::<Error>()),(2,z::<R<u64>>())]),
wide(&[(1,z::<R<Words>>()),(1,z::<&LD>()),(1,z::<R<()>>()),(1,z::<Error>()),(1,z::<()>()),(1,z::<J>()),(1,z::<ReadOutcome>()),(1,z::<R<ReadOutcome>>())]),
wide(&[(3,z::<u64>()),(1,z::<Option<u64>>()),(1,z::<ErrorCode>()),(1,z::<Error>()),(1,z::<R<u64>>())]),
wide(&[(1,z::<G>()),(1,z::<()>())])];
 let actual=[super::frames::plan(),super::frames::control(),super::frames::run(),super::frames::consume(),super::frames::read_three(),super::frames::read_at(),super::frames::finish(),super::frames::add(),super::frames::drop()];for(i,(a,e))in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.map(u128::from),Some(e),"寿命父{i}");}
 let local=expected.into_iter().try_fold(0_u128,|a,b|a.checked_add(b)).unwrap();assert_eq!(super::frames::all().map(u128::from),Some(local));
 let schema=const{cosmos_index::u64_schema_support_costs::<LifetimeKind,LifetimeKind>()}.unwrap();
 let g=known(const{cosmos_graph_schema::owned_source_tree_preflight_control_cost::<LifetimeKind>()});let checker=known(const{cosmos_graph_checker::owned_source_tree_query_planning_control_cost::<LifetimeKind>()});
 let sources=[g,checker,known(const{cosmos_runtime::resource_entry_static_control_cost::<u64>()}),known(cosmos_memory::shared_control_layout_control_cost::<u64>()),known(cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u64>()),schema.scalar as u128];
 let actual=super::static_support::sources().unwrap();for(a,e)in actual.into_iter().zip(sources){assert_eq!(a.map(u128::from),Some(e));}
 // 实际Read与owned Check查询均为两子槽；保留原Checker包络，不复制其生产父。
 let hq2=wide(&[(2,z::<Error>()),(3,z::<R<u64>>()),(4,z::<u64>()),(1,z::<Option<u64>>() )]);
 let hc2=wide(&[(2,z::<Error>()),(2,z::<R<u64>>()),(5,z::<u64>()),(1,z::<bool>()),(1,z::<Option<u64>>() )]);
 let mq=known(cosmos_memory::shared_query_planning_control_cost());
 let read_query=hq2.checked_add(g.max(mq).max(hc2.checked_add(schema.scalar as u128).unwrap())).unwrap();assert!(checker>=read_query);
 let e0=local.checked_add(*sources.iter().max().unwrap()).unwrap();assert_eq!(super::static_support::static_cost().map(u128::from),Some(e0));
 let read=cosmos_graph_checker::owned_source_tree_read_control_cost::<LifetimeKind>().unwrap()as u128;
 let result=cosmos_graph_checker::owned_source_tree_result_control_cost::<LifetimeKind>().unwrap()as u128;let entry=cosmos_runtime::resource_entry_control_cost::<u64>().unwrap()as u128;
 let control=super::control_cost().unwrap();assert_eq!(control as u128,e0.checked_add(read.max(result).max(entry)).unwrap());
 let plan=super::super::plan::plan().unwrap();let df=L::new(3).unwrap().allocation_layout().allocation_bytes();let dc=SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes();
 assert_eq!(plan.borrowed,df.checked_add(dc).unwrap());assert_eq!(plan.control,control);assert_eq!(plan.limit,plan.borrowed.checked_add(control).unwrap());
 for at in 0..6{let mut s=[Some(1);6];s[0]=Some(10000);s[at]=None;assert_eq!(super::static_support::combine(Some(1),&s),None);}
 assert_eq!(super::static_support::combine(None,&[Some(0)]),None);assert_eq!(super::static_support::combine(Some(u64::MAX),&[Some(1)]),None);
 assert_eq!(super::static_support::combine(Some(u64::MAX-1),&[Some(1)]),Some(u64::MAX));
 std::println!("TREE_FINAL_LIFE E0={e0}; A={local}; J_read={read_query}; C={checker}; E={control}; B={}; R=L={}",plan.borrowed,plan.limit);
}
