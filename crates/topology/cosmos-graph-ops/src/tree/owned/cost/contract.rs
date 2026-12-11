//! 编排逐父的独立u128参考，不调用生产项表生成期望。
extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken as T,Error,ErrorCode,Result as R};
use cosmos_graph_schema::{SourceTreeLayout as L0,OwnedSourceTreeLayout as L,SourceTreeCandidateView as V0};
use cosmos_graph_checker::{CheckedOwnedSourceTree,PreparedOwnedSourceTree};
use cosmos_index::U64KeySource;
use cosmos_memory::{BufferLayout,Building,Frozen,LoanBuffer};
use cosmos_runtime::{ResourceLedger,BudgetedBuffer};
use super::{frames as h,parent,query,arithmetic::{sum,maximum}};
struct K;type S=U64KeySource<'static,K>;type Ledger=ResourceLedger;
type C=CheckedOwnedSourceTree<'static,'static,'static,K>;type P=PreparedOwnedSourceTree<'static,K>;
type X=BufferLayout<u64>;type X8=BufferLayout<u8>;type Plan=(L0,L,X8);type View=V0<'static,'static,'static,K>;
type F=BudgetedBuffer<'static,u64,Frozen>;type B64=BudgetedBuffer<'static,u64,Building>;type B8=BudgetedBuffer<'static,u8,Building>;type Loan=LoanBuffer<'static,u64>;
type FR=core::result::Result<F,(Error,B64)>;type CR=core::result::Result<C,(Error,F)>;type PR=core::result::Result<P,(Error,C)>;
fn s<X>()->u128{size_of::<X>() as u128}
#[test]
fn independent_all_operation_frames_and_note_quote(){
 let plan=s::<u64>()+s::<R<L0>>()+s::<L0>()+s::<R<L>>()+s::<L>()+s::<&L0>()+s::<usize>()+s::<R<u64>>()+3*s::<u64>()
  +s::<bool>()+s::<R<usize>>()+s::<usize>()+s::<u64>()+s::<R<X8>>()+s::<X8>()+s::<Plan>()+s::<R<Plan>>()+2*s::<Error>();
 let detail=detailed_expected();
 let prepare=detail[5];let produce=detail[6];
 let copy=s::<&S>()+s::<&F>()+s::<&mut B64>()+s::<T<'_>>()+s::<&[u64]>()+s::<R<View>>()+s::<View>()+s::<&View>()+s::<Loan>()+s::<&mut Loan>()+s::<R<()>>()+s::<R<()>>()+2*s::<Error>();
 let check=detail[7];
 let expected=[plan,prepare,produce,copy,check,s::<F>()+s::<()>(),s::<B64>()+s::<()>(),s::<C>()+s::<()>(),
  2*s::<Error>()+3*s::<R<u64>>()+7*s::<u64>()+s::<Option<u64>>(),8*s::<u64>()+s::<bool>()+s::<Option<u64>>()+2*s::<R<u64>>()+2*s::<Error>(),detail[0],detail[1],detail[2],detail[3],detail[4],detail[8]];
 let actual=[h::plan(),h::prepare::<K>(),h::produce::<K>(),h::copy::<K>(),h::check::<K>(),h::drop_frozen(),h::drop_building(),h::drop_checked::<K>(),parent::query_frame(),parent::combine_frame(),h::error_facts::<K>(),h::failure_at::<K>(),h::observe_at::<K>(),h::prepare_planned::<K>(),h::prepare_for_entry::<K>(),h::prepare_checked::<K>()];
 for(i,(a,e))in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.unwrap() as u128,e,"operation H[{i}]");}
 let a:u128=expected.into_iter().sum();assert_eq!(parent::compute::<K>().unwrap() as u128,a);
 let old=crate::source_tree_build_checked_control_cost::<K>().unwrap();let producer=cosmos_graph_producer::owned_source_tree_producer_control_cost::<K>().unwrap();
 let checker=cosmos_graph_checker::owned_source_tree_checker_control_cost::<K>().unwrap();let result=cosmos_graph_checker::owned_source_tree_result_control_cost::<K>().unwrap();let entry=cosmos_runtime::resource_entry_control_cost::<u64>().unwrap();
 let child=old.max(producer).max(checker).max(result).max(entry);let scalar=cosmos_index::u64_schema_support_costs::<K,K>().unwrap().scalar;assert!(scalar<=child);
 let quote=query::owned_source_tree_operation_control_cost::<K>().unwrap();assert_eq!(quote as u128,a+child as u128);
 std::println!("07F C_O H={expected:?}; A={a}; old24={old}; producer={producer}; checker={checker}; result={result}; entry={entry}; C_O={quote}");
}
#[test]
fn strict_unknown_product_sum_and_real_final_overflow(){
 assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(maximum(&[Some(u64::MAX),None]),None);
 assert_eq!(query::combine(1,2,3,4,5,7,6),Ok(13));
 assert_eq!(query::combine(0,0,0,0,0,u64::MAX,1),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
}


use cosmos_diagnostics::{ErrorFacts as EF,NumberFact as NF,MissingFact as MF,Site,Position,Trigger};
use super::super::failure::{TreeFailureNote as FN,TreeResult as N};
fn detailed_expected()->[u128;9]{[
[(1_u128,s::<Error>()),(2_u128,s::<MF>()),(1_u128,s::<EF>())].into_iter().try_fold(0_u128,|a,(k,v)|a.checked_add(k.checked_mul(v)?)).unwrap(),
[(1_u128,s::<Error>()),(1_u128,s::<Site>()),(1_u128,s::<Position>()),(1_u128,s::<Trigger>()),(1_u128,s::<NF>()),(1_u128,s::<MF>()),(1_u128,s::<EF>()),(1_u128,s::<FN>())].into_iter().try_fold(0_u128,|a,(k,v)|a.checked_add(k.checked_mul(v)?)).unwrap(),
[(1_u128,s::<T<'_>>()),(1_u128,s::<Site>()),(1_u128,s::<R<()>>()),(1_u128,s::<Error>()),(1_u128,s::<Site>()),(1_u128,s::<Position>()),(1_u128,s::<Trigger>()),(1_u128,s::<NF>()),(1_u128,s::<MF>()),(1_u128,s::<FN>()),(1_u128,s::<()>()),(1_u128,s::<N<()>>())].into_iter().try_fold(0_u128,|a,(k,v)|a.checked_add(k.checked_mul(v)?)).unwrap(),
[(1_u128,s::<&S>()),(1_u128,s::<Plan>()),(1_u128,s::<&Ledger>()),(1_u128,s::<T<'_>>()),(1_u128,s::<L0>()),(1_u128,s::<L>()),(1_u128,s::<X8>()),(1_u128,s::<N<F>>()),(2_u128,s::<F>()),(1_u128,s::<FN>()),(1_u128,s::<N<C>>()),(2_u128,s::<C>()),(1_u128,s::<FN>()),(1_u128,s::<N<P>>())].into_iter().try_fold(0_u128,|a,(k,v)|a.checked_add(k.checked_mul(v)?)).unwrap(),
[(1_u128,s::<&S>()),(1_u128,s::<Plan>()),(1_u128,s::<&Ledger>()),(1_u128,s::<T<'_>>()),(1_u128,s::<Site>()),(1_u128,s::<N<()>>()),(1_u128,s::<FN>()),(1_u128,s::<N<P>>())].into_iter().try_fold(0_u128,|a,(k,v)|a.checked_add(k.checked_mul(v)?)).unwrap(),
[(1_u128,s::<&S>()),(1_u128,s::<&Ledger>()),(1_u128,s::<T<'_>>()),(1_u128,s::<R<()>>()),(1_u128,s::<Error>()),(1_u128,s::<u64>()),(1_u128,s::<R<Plan>>()),(2_u128,s::<Plan>()),(1_u128,s::<Error>()),(1_u128,s::<N<P>>()),(1_u128,s::<P>()),(1_u128,s::<FN>()),(1_u128,s::<Error>()),(1_u128,s::<R<P>>())].into_iter().try_fold(0_u128,|a,(k,v)|a.checked_add(k.checked_mul(v)?)).unwrap(),
[(1_u128,s::<&S>()),(1_u128,s::<L0>()),(1_u128,s::<L>()),(1_u128,s::<&Ledger>()),(1_u128,s::<T<'_>>()),(1_u128,s::<R<F>>()),(2_u128,s::<F>()),(1_u128,s::<Error>()),(1_u128,s::<Site>()),(1_u128,s::<N<()>>()),(1_u128,s::<FN>()),(1_u128,s::<&L>()),(1_u128,s::<X>()),(1_u128,s::<&X>()),(1_u128,s::<u64>()),(1_u128,s::<usize>()),(1_u128,s::<R<B64>>()),(2_u128,s::<B64>()),(1_u128,s::<Error>()),(1_u128,s::<NF>()),(1_u128,s::<&F>()),(1_u128,s::<&mut B64>()),(1_u128,s::<R<()>>()),(1_u128,s::<Error>()),(1_u128,s::<ErrorCode>()),(1_u128,s::<Result<F,(Error,B64)>>()),(1_u128,s::<F>()),(1_u128,s::<(Error,B64)>()),(1_u128,s::<Error>()),(1_u128,s::<B64>()),(4_u128,s::<Site>()),(4_u128,s::<Position>()),(4_u128,s::<Trigger>()),(4_u128,s::<NF>()),(4_u128,s::<MF>()),(4_u128,s::<FN>()),(1_u128,s::<N<F>>())].into_iter().try_fold(0_u128,|a,(k,v)|a.checked_add(k.checked_mul(v)?)).unwrap(),
[(1_u128,s::<&S>()),(1_u128,s::<F>()),(1_u128,s::<X8>()),(1_u128,s::<&Ledger>()),(1_u128,s::<T<'_>>()),(1_u128,s::<Site>()),(1_u128,s::<N<()>>()),(1_u128,s::<FN>()),(1_u128,s::<&X8>()),(1_u128,s::<u64>()),(1_u128,s::<R<B8>>()),(2_u128,s::<B8>()),(1_u128,s::<Error>()),(1_u128,s::<NF>()),(1_u128,s::<Result<C,(Error,F)>>()),(1_u128,s::<C>()),(1_u128,s::<(Error,F)>()),(1_u128,s::<Error>()),(1_u128,s::<F>()),(1_u128,s::<ErrorCode>()),(2_u128,s::<Site>()),(2_u128,s::<Position>()),(2_u128,s::<Trigger>()),(2_u128,s::<NF>()),(2_u128,s::<MF>()),(2_u128,s::<FN>()),(1_u128,s::<N<C>>())].into_iter().try_fold(0_u128,|a,(k,v)|a.checked_add(k.checked_mul(v)?)).unwrap(),
[(1_u128,s::<C>()),(1_u128,s::<&S>()),(1_u128,s::<Result<P,(Error,C)>>()),(1_u128,s::<P>()),(1_u128,s::<(Error,C)>()),(1_u128,s::<Error>()),(1_u128,s::<C>()),(1_u128,s::<Site>()),(1_u128,s::<Position>()),(1_u128,s::<Trigger>()),(1_u128,s::<NF>()),(1_u128,s::<MF>()),(1_u128,s::<FN>()),(1_u128,s::<N<P>>())].into_iter().try_fold(0_u128,|a,(k,v)|a.checked_add(k.checked_mul(v)?)).unwrap(),
]}
