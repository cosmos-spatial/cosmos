//! 独立完整类型u128核算，expected不调用本层生产H或聚合器。
extern crate std;
use core::cell::Cell;
use cosmos_foundation::{Error,ErrorCode,Result as R,CancellationState as State,CancellationToken as T};
use cosmos_diagnostics::{ErrorFacts as EF,NumberFact as NF,MissingFact as MF,TerminalFailureFacts as TF,ReportOutcome as RO,Site,Position,Trigger,Input,Resource,Operation,Module,Publication,Cleanup,LedgerStateFact,SnapshotMoment};
use cosmos_runtime::{ResourceLedger as LD,LedgerSnapshot as J,LedgerState,BudgetedBuffer};
use cosmos_index::U64KeySource as Src;
use cosmos_graph_checker::{OwnedSourceTreeResult as G,PreparedOwnedSourceTree as P,CheckedOwnedSourceTree as C};
use cosmos_graph_schema::{SourceTreeLayout as L0,OwnedSourceTreeLayout as L};
use cosmos_memory::{BufferLayout,SharedControlLayout as CL,Building,Frozen};
use super::super::super::{types::{TreeEntryPlan as EP,TreeResources as TR,TreeShapeFacts as SF,TreeResourceFacts as RF,TreePlanningProgress as PG},super::{plan::OwnedPlan as OP,failure::{TreeFailureNote as FN,TreeResult as N}},observation::{Trace,ReportCapture,Count,Phase,Expected}};
type X=BufferLayout<u64>;type X8=BufferLayout<u8>;type F<'a>=BudgetedBuffer<'a,u64,Frozen>;type B<'a>=BudgetedBuffer<'a,u64,Building>;type B8<'a>=BudgetedBuffer<'a,u8,Building>;
struct K;
fn z<T>()->u128{core::mem::size_of::<T>()as u128}
fn wide(a:&[(u128,u128)])->u128{a.iter().try_fold(0_u128,|t,(k,v)|t.checked_add(k.checked_mul(*v)?)).unwrap()}
fn known(v:Option<u64>)->u128{u128::from(v.unwrap())}
#[test]
fn complete_production_31_parents_16_sources_and_test_delta(){
 let expected=[wide(&[(1,z::<&[u64]>()),(1,z::<Option<&State>>()),(1,z::<R<G<K>>>())]),
wide(&[(1,z::<&[u64]>()),(1,z::<&State>()),(1,z::<Option<&State>>()),(1,z::<R<G<K>>>())]),
wide(&[(1,z::<&[u64]>()),(1,z::<Option<&State>>()),(1,z::<u64>()),(1,z::<&State>()),(1,z::<T<'_>>()),(1,z::<PG>()),(1,z::<Site>()),(1,z::<N<()>>()),(1,z::<FN>()),(1,z::<Error>()),(1,z::<&mut PG>()),(1,z::<N<(Src<'_,K>,u64)>>()),(2,z::<(Src<'_,K>,u64)>()),(1,z::<Src<'_,K>>()),(1,z::<u64>()),(1,z::<FN>()),(1,z::<Error>()),(1,z::<&Src<'_,K>>()),(1,z::<&mut PG>()),(1,z::<N<EP>>()),(2,z::<EP>()),(1,z::<FN>()),(1,z::<Error>()),(1,z::<OP>()),(1,z::<TR>()),(1,z::<u64>()),(1,z::<R<LD>>()),(2,z::<LD>()),(1,z::<Error>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<MF>()),(1,z::<FN>()),(1,z::<Error>()),(1,z::<&Src<'_,K>>()),(1,z::<&LD>()),(1,z::<N<P<'_,K>>>()),(2,z::<P<'_,K>>()),(1,z::<FN>()),(1,z::<SF>()),(1,z::<Error>()),(1,z::<N<G<K>>>()),(1,z::<G<K>>()),(1,z::<FN>()),(1,z::<SF>()),(1,z::<Error>()),(1,z::<R<G<K>>>())]),
wide(&[(1,z::<Error>()),(2,z::<MF>()),(1,z::<EF>())]),
wide(&[(1,z::<Error>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<MF>()),(1,z::<EF>()),(1,z::<FN>())]),
wide(&[(1,z::<T<'_>>()),(1,z::<Site>()),(1,z::<R<()>>()),(1,z::<Error>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<MF>()),(1,z::<FN>()),(1,z::<()>()),(1,z::<N<()>>())]),
wide(&[(9,z::<Option<u64>>()),(1,z::<SF>()),(1,z::<RF>()),(1,z::<PG>())]),
wide(&[(1,z::<Option<u64>>()),(1,z::<u64>()),(1,z::<NF>())]),
wide(&[(1,z::<SF>()),(4,z::<NF>()),(1,z::<Input>())]),
wide(&[(1,z::<&[u64]>()),(1,z::<Option<&State>>()),(2,z::<R<Option<crate::borrowed_bytes::BorrowedByteRange>>>()),(4,z::<Option<crate::borrowed_bytes::BorrowedByteRange>>()),(2,z::<Error>()),(2,z::<Site>()),(2,z::<Position>()),(2,z::<Trigger>()),(2,z::<NF>()),(2,z::<MF>()),(2,z::<FN>()),(1,z::<[Option<crate::borrowed_bytes::BorrowedByteRange>;2]>()),(1,z::<&mut[Option<crate::borrowed_bytes::BorrowedByteRange>;2]>()),(1,z::<R<u64>>()),(1,z::<u64>()),(1,z::<Error>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<MF>()),(1,z::<FN>()),(1,z::<N<u64>>())]),
wide(&[(1,z::<&[u64]>()),(1,z::<Option<&State>>()),(1,z::<&mut PG>()),(1,z::<usize>()),(1,z::<R<u64>>()),(2,z::<u64>()),(1,z::<Error>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<MF>()),(1,z::<FN>()),(1,z::<Option<u64>>()),(1,z::<N<u64>>()),(2,z::<u64>()),(1,z::<FN>()),(1,z::<Option<u64>>()),(1,z::<R<Src<'_,K>>>()),(2,z::<Src<'_,K>>()),(1,z::<Error>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<MF>()),(1,z::<FN>()),(1,z::<(Src<'_,K>,u64)>()),(1,z::<N<(Src<'_,K>,u64)>>())]),
wide(&[(1,z::<&OP>()),(1,z::<&mut SF>()),(1,z::<&L0>()),(1,z::<usize>()),(1,z::<R<u64>>()),(2,z::<u64>()),(1,z::<Error>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<MF>()),(1,z::<FN>()),(1,z::<bool>()),(1,z::<u64>()),(1,z::<&X8>()),(1,z::<u64>()),(3,z::<Option<u64>>()),(1,z::<()>()),(1,z::<N<()>>())]),
wide(&[(3,z::<u64>()),(1,z::<Option<u64>>()),(1,z::<ErrorCode>()),(1,z::<Error>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<MF>()),(1,z::<FN>()),(1,z::<N<u64>>())]),
wide(&[(1,z::<&Src<'_,K>>()),(1,z::<u64>()),(1,z::<&mut PG>()),(1,z::<u64>()),(1,z::<R<OP>>()),(2,z::<OP>()),(1,z::<Error>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<MF>()),(1,z::<FN>()),(1,z::<&OP>()),(1,z::<&mut SF>()),(1,z::<N<()>>()),(1,z::<FN>()),(1,z::<R<CL<u64>>>()),(2,z::<CL<u64>>()),(1,z::<Error>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<MF>()),(1,z::<FN>()),(1,z::<&L0>()),(1,z::<&L>()),(1,z::<&X8>()),(1,z::<&CL<u64>>()),(2,z::<X>()),(2,z::<&X>()),(5,z::<u64>()),(2,z::<bool>()),(3,z::<N<u64>>()),(6,z::<u64>()),(3,z::<FN>()),(1,z::<R<u64>>()),(2,z::<u64>()),(1,z::<Error>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<MF>()),(1,z::<FN>()),(4,z::<Option<u64>>()),(1,z::<TR>()),(1,z::<EP>()),(1,z::<N<EP>>())]),
wide(&[(1,z::<&Src<'_,K>>()),(1,z::<OP>()),(1,z::<&LD>()),(1,z::<T<'_>>()),(1,z::<L0>()),(1,z::<L>()),(1,z::<X8>()),(1,z::<N<F<'_>>>()),(2,z::<F<'_>>()),(1,z::<FN>()),(1,z::<N<C<'_,'_,'_,K>>>()),(2,z::<C<'_,'_,'_,K>>()),(1,z::<FN>()),(1,z::<N<P<'_,K>>>())]),
wide(&[(1,z::<&Src<'_,K>>()),(1,z::<OP>()),(1,z::<&LD>()),(1,z::<T<'_>>()),(1,z::<Site>()),(1,z::<N<()>>()),(1,z::<FN>()),(1,z::<N<P<'_,K>>>())]),
wide(&[(1,z::<&Src<'_,K>>()),(1,z::<&LD>()),(1,z::<T<'_>>()),(1,z::<R<()>>()),(1,z::<Error>()),(1,z::<u64>()),(1,z::<R<OP>>()),(2,z::<OP>()),(1,z::<Error>()),(1,z::<N<P<'_,K>>>()),(1,z::<P<'_,K>>()),(1,z::<FN>()),(1,z::<Error>()),(1,z::<R<P<'_,K>>>())]),
wide(&[(1,z::<&Src<'_,K>>()),(1,z::<L0>()),(1,z::<L>()),(1,z::<&LD>()),(1,z::<T<'_>>()),(1,z::<R<F<'_>>>()),(2,z::<F<'_>>()),(1,z::<Error>()),(1,z::<Site>()),(1,z::<N<()>>()),(1,z::<FN>()),(1,z::<&L>()),(1,z::<X>()),(1,z::<&X>()),(1,z::<u64>()),(1,z::<usize>()),(1,z::<R<B<'_>>>()),(2,z::<B<'_>>()),(1,z::<Error>()),(1,z::<NF>()),(1,z::<&F<'_>>()),(1,z::<&mut B<'_>>()),(1,z::<R<()>>()),(1,z::<Error>()),(1,z::<ErrorCode>()),(1,z::<Result<F<'_>,(Error,B<'_>)>>()),(1,z::<F<'_>>()),(1,z::<(Error,B<'_>)>()),(1,z::<Error>()),(1,z::<B<'_>>()),(4,z::<Site>()),(4,z::<Position>()),(4,z::<Trigger>()),(4,z::<NF>()),(4,z::<MF>()),(4,z::<FN>()),(1,z::<N<F<'_>>>())]),
wide(&[(1,z::<&Src<'_,K>>()),(1,z::<F<'_>>()),(1,z::<X8>()),(1,z::<&LD>()),(1,z::<T<'_>>()),(1,z::<Site>()),(1,z::<N<()>>()),(1,z::<FN>()),(1,z::<&X8>()),(1,z::<u64>()),(1,z::<R<B8<'_>>>()),(2,z::<B8<'_>>()),(1,z::<Error>()),(1,z::<NF>()),(1,z::<Result<C<'_,'_,'_,K>,(Error,F<'_>)>>()),(1,z::<C<'_,'_,'_,K>>()),(1,z::<(Error,F<'_>)>()),(1,z::<Error>()),(1,z::<F<'_>>()),(1,z::<ErrorCode>()),(2,z::<Site>()),(2,z::<Position>()),(2,z::<Trigger>()),(2,z::<NF>()),(2,z::<MF>()),(2,z::<FN>()),(1,z::<N<C<'_,'_,'_,K>>>())]),
wide(&[(1,z::<C<'_,'_,'_,K>>()),(1,z::<&Src<'_,K>>()),(1,z::<Result<P<'_,K>,(Error,C<'_,'_,'_,K>)>>()),(1,z::<P<'_,K>>()),(1,z::<(Error,C<'_,'_,'_,K>)>()),(1,z::<Error>()),(1,z::<C<'_,'_,'_,K>>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<MF>()),(1,z::<FN>()),(1,z::<N<P<'_,K>>>())]),
wide(&[(1,z::<P<'_,K>>()),(1,z::<T<'_>>()),(1,z::<Result<G<K>,(Error,P<'_,K>)>>()),(1,z::<G<K>>()),(1,z::<(Error,P<'_,K>)>()),(1,z::<Error>()),(1,z::<P<'_,K>>()),(1,z::<ErrorCode>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<MF>()),(1,z::<FN>()),(1,z::<N<G<K>>>())]),
wide(&[(1,z::<FN>()),(1,z::<PG>()),(1,z::<Error>()),(1,z::<TF>()),(1,z::<&TF>()),(1,z::<RO>()),(1,z::<Error>())]),
wide(&[(1,z::<FN>()),(1,z::<SF>()),(1,z::<u64>()),(1,z::<&LD>()),(4,z::<Error>()),(2,z::<R<()>>()),(1,z::<J>()),(1,z::<Cleanup>()),(1,z::<MF>()),(1,z::<EF>()),(1,z::<TF>()),(1,z::<&TF>()),(1,z::<RO>()),(1,z::<Error>())]),
wide(&[(1,z::<FN>()),(1,z::<PG>()),(1,z::<EF>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<SF>()),(1,z::<RF>()),(1,z::<Input>()),(5,z::<NF>()),(1,z::<Resource>()),(1,z::<Operation>()),(1,z::<Module>()),(1,z::<Publication>()),(1,z::<Cleanup>()),(1,z::<TF>())]),
wide(&[(1,z::<FN>()),(1,z::<SF>()),(1,z::<J>()),(1,z::<u64>()),(1,z::<Cleanup>()),(1,z::<EF>()),(1,z::<Site>()),(1,z::<Position>()),(1,z::<Trigger>()),(1,z::<NF>()),(1,z::<Input>()),(1,z::<LedgerState>()),(1,z::<LedgerStateFact>()),(1,z::<Publication>()),(1,z::<SnapshotMoment>()),(1,z::<NF>()),(1,z::<Resource>()),(1,z::<Operation>()),(1,z::<Module>()),(1,z::<TF>())]),
wide(&[(4,z::<u64>()),(2,z::<R<u64>>()),(1,z::<Option<u64>>()),(2,z::<Error>()),(1,z::<ErrorCode>())]),
wide(&[(1,z::<Src<'_,K>>()),(1,z::<()>())]),
wide(&[(1,z::<F<'_>>()),(1,z::<()>())]),
wide(&[(1,z::<B<'_>>()),(1,z::<()>())]),
wide(&[(1,z::<C<'_,'_,'_,K>>()),(1,z::<()>())]),
wide(&[(1,z::<P<'_,K>>()),(1,z::<()>())])];
 let terms=super::super::static_support::local_terms::<K>();for(i,((coefficient,a),e))in terms.into_iter().zip(expected).enumerate(){assert_eq!(coefficient,1);assert_eq!(a.map(u128::from),Some(e),"最终入口父{i}");}
 let sources=[
 known(cosmos_foundation::error_new_control_cost()),known(cosmos_foundation::checked_usize_to_u64_control_cost()),known(cosmos_foundation::checked_u64_binary_control_cost()),
 known(cosmos_foundation::cancellation_token_control_cost()),known(cosmos_foundation::cancellation_token_creation_control_cost()),
 known(const{crate::borrowed_bytes::u64_slice_range_control_cost()}),known(const{crate::borrowed_bytes::cancellation_range_control_cost()}),known(const{crate::borrowed_bytes::union_two_control_cost()}),
 known(const{cosmos_index::u64_source_preflight_control_cost::<K>()}),known(const{cosmos_graph_schema::owned_source_tree_preflight_control_cost::<K>()}),
 known(const{crate::tree::owned::cost::preflight_control_cost::<K>()}),known(const{cosmos_runtime::resource_entry_static_control_cost::<u64>()}),
 known(cosmos_memory::shared_control_layout_control_cost::<u64>()),known(cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u64>()),
 known(cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u8>()),known(cosmos_diagnostics::terminal_failure_report_control_cost())];
 let actual=super::super::static_support::sources::<K>();for(a,e)in actual.into_iter().zip(sources){assert_eq!(a.map(u128::from),Some(e));}
 let local=expected.into_iter().try_fold(0_u128,|a,b|a.checked_add(b)).unwrap();let peak=*sources.iter().max().unwrap();let e0=local.checked_add(peak).unwrap();
 assert_eq!(const{super::super::static_support::entry_static_parts::<K>()}.map(|(a,b,e)|(u128::from(a),u128::from(b),u128::from(e))),Some((local,peak,e0)));
 let production=super::super::creation_control_cost::<K>().unwrap();let operation=crate::owned_source_tree_operation_control_cost::<K>().unwrap();
 assert_eq!(u128::from(production),e0.checked_add(operation as u128).unwrap());
 let delta=independent_delta();assert_eq!(super::static_support::delta().map(u128::from),Some(delta));
 let test=super::test_creation_control_cost::<K>().unwrap();assert_eq!(test.checked_sub(production).map(u128::from),Some(delta));
 assert_eq!(const{super::require_test_cover::<K>()}.checked_sub(e0 as u64).map(u128::from),Some(delta));
 let s=super::super::arithmetic::sum;let m=super::super::arithmetic::maximum;
 for at in 0..16{let mut values=[Some(1);16];values[0]=Some(10000);values[at]=None;assert_eq!(m(&values),None);}
 assert_eq!(s(&[(0,None)]),None);assert_eq!(s(&[(2,Some(u64::MAX))]),None);assert_eq!(s(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
 std::println!("TREE_FINAL E0={e0}; A={local}; static_peak={peak}; E={production}; delta_test={delta}; E_test={test}");
}
fn cell_reference()->u128{
 let get=wide(&[(1,z::<&core::cell::UnsafeCell<Trace>>()),(1,z::<*const core::cell::UnsafeCell<Trace>>()),(1,z::<*const Trace>()),(1,z::<*mut Trace>())]);
 let read=wide(&[(1,z::<*const Trace>()),(1,z::<Trace>())]);let write=wide(&[(1,z::<*mut Trace>()),(1,z::<Trace>()),(1,z::<()>() )]);
 let mem=wide(&[(1,z::<&mut Trace>()),(3,z::<Trace>()),(1,z::<*const Trace>()),(1,z::<*mut Trace>()),(1,read.max(write))]);
 wide(&[(1,z::<&Cell<Trace>>()),(2,z::<Trace>()),(1,z::<*mut Trace>()),(1,z::<&mut Trace>()),(1,get.max(mem))])
}
fn independent_delta()->u128{
 let before=wide(&[(1,z::<&Cell<Trace>>()),(3,z::<Trace>()),(2,z::<Phase>()),(2,z::<Count>()),(2,z::<bool>()),(1,z::<()>() )]);
 let after=wide(&[(1,z::<&Cell<Trace>>()),(1,z::<TF>()),(1,z::<RO>()),(1,z::<ReportCapture>()),(3,z::<Trace>()),(2,z::<Phase>()),(2,z::<Count>()),(4,z::<bool>()),(1,z::<&Option<ReportCapture>>()),(1,z::<&ReportCapture>()),(1,z::<Option<ReportCapture>>()),(1,z::<()>() )]);
 let query=wide(&[(2,z::<R<u64>>()),(4,z::<u64>()),(1,z::<Option<u64>>()),(2,z::<Error>()),(1,z::<ErrorCode>() )]);
 let advance=wide(&[(2,z::<Count>())]);let child=cell_reference().max(advance).max(known(cosmos_foundation::native_u64_checked_binary_control_cost())).max(known(cosmos_foundation::error_new_control_cost()));
 assert_eq!(super::super::super::observation::cost::before().map(u128::from),Some(before));
 assert_eq!(super::super::super::observation::cost::after().map(u128::from),Some(after));
 assert_eq!(super::super::super::observation::cost::cell_replace::<Trace>().map(u128::from),Some(cell_reference()));
 wide(&[(1,z::<Cell<Trace>>()),(1,z::<&Cell<Trace>>()),(2,z::<&Cell<Trace>>()),(4,z::<()>()),(1,before),(1,after),(1,query),(1,child)])
}
