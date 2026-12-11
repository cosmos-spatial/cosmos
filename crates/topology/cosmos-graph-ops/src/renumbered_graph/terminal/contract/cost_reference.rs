//! 完整逐父u128和来源关系独参；未改基础报价作为具名叶，非本包重新证明。
extern crate std;
mod observed;
mod frames;
mod dynamic;
use cosmos_foundation::{Error,Result as R,CancellationToken as Tok};
use cosmos_graph_schema::{VertexKind as V,EdgeKind as E};
use cosmos_graph_checker::PreparedDirectedRenumberedGraph as Prep;
use super::super::cost;
fn z<T>()->u128{core::mem::size_of::<T>()as u128}
fn known(value:Option<u64>)->u128{u128::from(value.expect("必需基础来源未知"))}
fn add(values:&[u128])->u128{values.iter().try_fold(0_u128,|a,b|a.checked_add(*b)).expect("独参u128和溢出")}
fn narrow(value:u128)->u64{u64::try_from(value).expect("独参超出u64")}

pub(super) fn operation()->u128{
 use super::operation_reference as b;
 let delta=observed::deltas();let h=observed::helpers();
 let parents=[b::query(),b::prepare()+delta[0],b::construct()+delta[1],b::endpoints()+delta[2],b::payload()+delta[3],b::scalars()+delta[4],b::origins()+delta[5],b::references()+delta[6],b::append64(),b::append8(),b::copy64(),b::copy8(),b::leaves(),b::drops(),b::inverse_v(),b::inverse_step_v(),b::inverse_e(),b::inverse_step_e(),observed::wrapper(),add(&h)];
 for(at,(actual,expected))in crate::renumbered_graph::cost::parent_values().into_iter().zip(parents).enumerate(){assert_eq!(actual.map(u128::from),Some(expected),"Ops完整父{at}");}
 let schema=cosmos_index::u64_schema_support_costs::<V,E>().unwrap();let bitmap=cosmos_index::u8_bitmap_check_support_costs().unwrap();let wide=cosmos_memory::loan_control_costs::<u64>().unwrap();let narrow_loan=cosmos_memory::loan_control_costs::<u8>().unwrap();let v=cosmos_index::permutation_read_support_costs::<V>().unwrap();let e=cosmos_index::permutation_read_support_costs::<E>().unwrap();
 let mut support=0_u128;for value in[schema.scalar,schema.domain,schema.layout,schema.loan,schema.two_buffer_cost_query,bitmap.bytes,bitmap.prepare,bitmap.reset,bitmap.mark,bitmap.layout,bitmap.two_buffer_cost_query,wide.len,wide.capacity,wide.slice,wide.append,wide.truncate,wide.mut_slice,wide.fill,narrow_loan.len,narrow_loan.capacity,narrow_loan.slice,narrow_loan.append,narrow_loan.truncate,narrow_loan.mut_slice,narrow_loan.fill,v.check_domains,v.to_new,e.check_domains,e.to_new]{support=support.max(u128::from(value));}
 for value in[z::<&[u64]>()+z::<usize>()+z::<Option<&u64>>(),z::<&[u8]>()+z::<usize>()+z::<Option<&u8>>(),3*z::<usize>()+z::<bool>(),3*z::<u64>()+z::<bool>(),known(cosmos_foundation::checked_usize_to_u64_control_cost()),known(cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u64>()),known(cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u8>()),z::<&[u64]>()+z::<usize>(),z::<&[u8]>()+z::<usize>()]{support=support.max(value);}
 let child=[cosmos_graph_schema::directed_renumbered_graph_schema_control_cost(),cosmos_graph_checker::directed_renumbered_graph_checker_control_cost(),cosmos_graph_checker::directed_renumbered_graph_result_control_cost(),cosmos_graph_producer::directed_topology_producer_control_cost(),cosmos_graph_producer::directed_u64_columns_producer_control_cost(),cosmos_graph_producer::directed_origins_producer_control_cost(),cosmos_graph_producer::directed_reference_columns_producer_control_cost(),cosmos_graph_producer::directed_renumbered_endpoints_producer_control_cost(),cosmos_graph_checker::directed_endpoint_renumbering_control_cost(),cosmos_index::permutation_control_cost::<V>(),cosmos_index::permutation_control_cost::<E>(),cosmos_runtime::resource_entry_control_cost::<u64>(),cosmos_runtime::resource_entry_control_cost::<u8>(),cosmos_runtime::two_buffer_control_cost::<u64>(),cosmos_runtime::two_buffer_control_cost::<u8>()].into_iter().map(|value|u128::from(value.unwrap())).max().unwrap();
 add(&[add(&parents),support.max(child)])
}
pub(super) fn expected_static()->(u128,u128,u128){
 let h=frames::all();for(at,(actual,expected))in cost::held_values().into_iter().zip(h).enumerate(){assert_eq!(actual.map(u128::from),Some(expected),"终止完整父F{:02}",at+1);}
 let bitmap=cosmos_index::u8_bitmap_check_support_costs().unwrap();
 let observe=z::<Tok>()+z::<bool>()+z::<Error>()+z::<R<()>>()+known(cosmos_foundation::cancellation_token_control_cost()).max(known(cosmos_foundation::error_new_control_cost()));
 let called=[known(cosmos_foundation::cancellation_token_creation_control_cost()),observe,known(cosmos_foundation::error_new_control_cost()),known(cosmos_foundation::checked_usize_to_u64_control_cost()),known(cosmos_foundation::checked_u64_binary_control_cost()),known(cosmos_memory::buffer_layout_for_capacity_control_cost::<u64>()),known(cosmos_memory::buffer_layout_for_capacity_control_cost::<u8>()),known(cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u64>()),known(cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u8>()),known(cosmos_memory::shared_control_layout_control_cost::<u64>()),u128::from(bitmap.bytes),known(crate::borrowed_bytes::u64_slice_range_control_cost()),known(crate::borrowed_bytes::u8_slice_range_control_cost()),known(crate::borrowed_bytes::cancellation_range_control_cost()),known(crate::borrowed_bytes::union_eighteen_control_cost()),known(cosmos_runtime::resource_entry_static_control_cost::<u64>()),known(cosmos_diagnostics::terminal_failure_report_control_cost()),z::<&[u64]>()+z::<usize>(),z::<&[u8]>()+z::<usize>(),known(cosmos_graph_schema::directed_renumbered_graph_preflight_control_cost()),known(cosmos_graph_producer::directed_renumbered_graph_query_planning_control_cost()),known(cosmos_graph_checker::directed_renumbered_graph_query_planning_control_cost()),known(crate::renumbered_graph::cost::preflight_control_cost()),z::<Prep>()+z::<()>()];
 for(at,(actual,expected))in cost::called_values().into_iter().zip(called).enumerate(){assert_eq!(actual.map(u128::from),Some(expected),"终止静态来源{at}");}
 let a=add(&h);let k=*called.iter().max().unwrap();(a,k,add(&[a,k]))
}
#[test]
fn observed_operation_and_terminal_costs_match_u128(){
 let op=operation();assert_eq!(crate::directed_renumbered_graph_operation_control_cost().unwrap(),narrow(op));let(a,k,e0)=expected_static();assert_eq!(cost::static_parts(),Some((narrow(a),narrow(k),narrow(e0))));
 let delta=super::trace_reference::expected_delta();let expected=add(&[a,k.max(op),delta]);assert_eq!(cost::terminal_control_cost().unwrap(),narrow(expected));std::println!("GRAPH_TERMINAL_COST A={a} K={k} E0={e0} operation={op} delta={delta} E_test={expected}");
 dynamic::verify_general_plans(expected);
}
#[test]
fn strict_required_sources_and_overflow_reject(){
 let held=[Some(1);25];let called=[Some(2);24];assert_eq!(cost::combine(&held,&called),Some((25,2,27)));
 for at in 0..held.len(){let mut missing=held;missing[at]=None;assert_eq!(cost::combine(&missing,&called),None);}
 for at in 0..called.len(){let mut missing=called;missing[at]=None;assert_eq!(cost::combine(&held,&missing),None);}
 let mut overflow=held;overflow[0]=Some(u64::MAX);assert_eq!(cost::combine(&overflow,&called),None);let mut overflow_called=called;overflow_called[0]=Some(u64::MAX);assert_eq!(cost::combine(&held,&overflow_called),None);
 assert_eq!(cost::arithmetic::sum(&[(0,None)]),None);assert_eq!(cost::arithmetic::sum(&[(2,Some(u64::MAX))]),None);assert_eq!(cost::arithmetic::maximum(&[Some(u64::MAX),None]),None);
}
