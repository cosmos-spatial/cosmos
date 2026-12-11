//! 固定阶段的完整父、静态查询、D/T和R/L宽参考；不以运行期成功补E0。
extern crate std;
mod prepare;
use core::cell::Cell;
use cosmos_foundation::{CancellationState as State,CancellationToken as Tok,Error,ErrorCode,Result as R};
use cosmos_graph_checker::{PreparedDirectedRenumberedGraph as Prep,DirectedRenumberedGraphResult as Obj};
use cosmos_graph_schema::DirectedRenumberedGraphLayout as GL;
use cosmos_memory::{BufferLayout as X,SharedControlLayout as CL};
use cosmos_runtime::{ResourceLedger as LD,LedgerSnapshot as Snap,LedgerState as LS,PendingCharge as PC};
use super::{trace::{Trace,Expected},stage::types::{GreenWork,GreenEvidence,Settlement}};
use super::super::raw::RawGraphInputs as Raw;
fn size<T>()->u128{core::mem::size_of::<T>()as u128}
fn add(values:&[u128])->u128{values.iter().try_fold(0_u128,|a,b|a.checked_add(*b)).unwrap()}
fn m<T>()->u128{size::<R<T>>()+2*size::<T>()+size::<Error>()}
fn c()->u128{size::<Option<u64>>()+2*size::<u64>()+size::<ErrorCode>()+size::<Error>()}
fn planner()->u128{size::<u64>()+m::<GL>()+size::<&GL>()+size::<X<u64>>()+size::<&X<u64>>()+m::<X<u64>>()+size::<&X<u64>>()+m::<CL<u64>>()+size::<&CL<u64>>()+3*size::<u64>()+4*c()+size::<bool>()+size::<u64>()+size::<R<u64>>()}
fn settle()->u128{size::<&LD>()+2*size::<Snap>()+size::<LS>()+2*size::<R<()>>()+2*size::<Settlement>()}
fn query()->u128{3*size::<Option<u64>>()+9*size::<u64>()+3*size::<ErrorCode>()+4*size::<Error>()+size::<bool>()+2*size::<R<u64>>()}
fn local()->u128{2*size::<[u64;1]>()+2*size::<&[u64;1]>()+2*size::<&[u64]>()+size::<State>()+size::<&State>()+size::<Tok>()}
fn worker()->u128{
 2*size::<&[u64]>()+size::<&LD>()+size::<&State>()+size::<Tok>()+size::<u64>()+size::<bool>()+size::<&Cell<Trace>>()+m::<Prep>()+m::<PC>()+2*size::<Snap>()+2*size::<Option<PC>>()+size::<PC>()+size::<&[u64]>()+size::<&[u8]>()+size::<Raw>()+size::<&Raw>()+size::<Option<&Cell<Trace>>>()+4*size::<()>()+size::<R<Obj>>()+size::<Obj>()+size::<ErrorCode>()+3*size::<Error>()+size::<GreenWork>()+size::<R<GreenWork>>()
}
fn outer()->u128{size::<bool>()+size::<u64>()+3*m::<u64>()+size::<u64>()+c()+m::<LD>()+size::<&LD>()+local()+size::<Cell<Trace>>()+size::<&Cell<Trace>>()+2*size::<Trace>()+size::<()>()+size::<Expected>()+m::<GreenWork>()+size::<Settlement>()+size::<R<()>>()+size::<Snap>()+size::<Error>()+size::<GreenEvidence>()+size::<R<GreenEvidence>>()}
#[test]
fn red_green_frames_queries_and_resources_match_u128(){
 let _cover=const{super::stage::cost::require_green_cover()};let(reset,finish)=super::trace_reference::lifecycle();let h=[outer(),worker(),settle(),planner(),prepare::frame(),query(),reset,finish];
 for(at,(actual,expected))in super::stage::cost::held_values().into_iter().zip(h).enumerate(){assert_eq!(actual.map(u128::from),Some(expected),"完整GREEN阶段父{at}");}
 let(_,_,terminal_e0)=super::cost_reference::expected_static();let delta=super::trace_reference::expected_delta();let e0_test=terminal_e0.checked_add(delta).unwrap();
 let called=[u128::from(cosmos_graph_schema::directed_renumbered_graph_preflight_control_cost().unwrap()),u128::from(cosmos_memory::buffer_layout_for_capacity_control_cost::<u64>().unwrap()),u128::from(cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u64>().unwrap()),u128::from(cosmos_memory::shared_control_layout_control_cost::<u64>().unwrap()),u128::from(cosmos_runtime::resource_entry_static_control_cost::<u64>().unwrap()),u128::from(cosmos_foundation::cancellation_token_creation_control_cost().unwrap()),u128::from(cosmos_foundation::native_u64_checked_binary_control_cost().unwrap()),u128::from(cosmos_foundation::error_new_control_cost().unwrap()),super::trace_reference::request(),e0_test,super::trace_reference::cell_replace(),size::<Trace>()+size::<()>()];
 for(at,(actual,expected))in super::stage::cost::called_values().into_iter().zip(called).enumerate(){assert_eq!(actual.map(u128::from),Some(expected),"完整阶段静态来源{at}");}
 let a=add(&h);let k=*called.iter().max().unwrap();assert_eq!(super::stage::cost::static_parts().map(|(a,k,e)|(u128::from(a),u128::from(k),u128::from(e))),Some((a,k,a+k)));
 let(terminal_a,terminal_k,_)=super::cost_reference::expected_static();let terminal_e=terminal_a+terminal_k.max(super::cost_reference::operation())+delta;let exit=a+k.max(terminal_e);assert_eq!(super::stage::cost::green_stage_control_cost().unwrap(),u64::try_from(exit).unwrap());
 let f=64_u128;let o=8_u128;let control=u128::from(CL::<u64>::for_type().unwrap().allocation_bytes());let d=(f+2*o).max(f+control);for extra in[0,1]{let t=(f+2*o).max(f+control+extra);let actual=super::stage::planner::empty_stage_reserve_peak(extra as u64).unwrap();assert_eq!(u128::from(actual),t);assert_eq!(exit+t,exit.checked_add(t).unwrap());}assert_eq!(u128::from(super::stage::planner::empty_stage_reserve_peak(0).unwrap()),d);
 // RED十来源与GREEN十二来源的严格纯组合责任，不运行已退休坏模型。
 for count in[10,12]{for at in 0..count{let mut sources=[Some(1);12];sources[at]=None;assert_eq!(super::super::cost::arithmetic::maximum(&sources[..count]),None);}}
 std::println!("GRAPH_TERMINAL_STAGE_COST A={a} K={k} E0={} E={exit} D={d}",a+k);
}
