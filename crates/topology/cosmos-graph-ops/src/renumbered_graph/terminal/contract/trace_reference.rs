//! 非Copy Trace及Cell/固定原子链的独立u128参考。
use core::{cell::{Cell,UnsafeCell},sync::atomic::{AtomicBool,Ordering}};
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result as R};
use cosmos_diagnostics::{TerminalFailureFacts,ReportOutcome};
use super::{trace::{Trace,ReportCapture,Phase,Count,Expected},trace_cost};
fn z<T>()->u128{core::mem::size_of::<T>()as u128}
pub(super) fn lifecycle()->(u128,u128){(z::<&Cell<Trace>>()+5*z::<Trace>()+z::<&Trace>()+z::<Phase>()+2*z::<bool>(),z::<&Cell<Trace>>()+z::<Expected>()+3*z::<Trace>()+z::<Phase>()+2*z::<bool>())}
fn before()->u128{z::<&Cell<Trace>>()+3*z::<Trace>()+2*z::<Phase>()+2*z::<Count>()+2*z::<bool>()+z::<()>()}
fn after()->u128{z::<&Cell<Trace>>()+z::<TerminalFailureFacts>()+z::<ReportOutcome>()+z::<ReportCapture>()+3*z::<Trace>()+2*z::<Phase>()+2*z::<Count>()+4*z::<bool>()+z::<&Option<ReportCapture>>()+z::<&ReportCapture>()+z::<Option<ReportCapture>>()+z::<()>()}
pub(super) fn cell_replace()->u128{
 let get=z::<&UnsafeCell<Trace>>()+z::<*const UnsafeCell<Trace>>()+z::<*const Trace>()+z::<*mut Trace>();let read=z::<*const Trace>()+z::<Trace>();let write=z::<*mut Trace>()+z::<Trace>()+z::<()>();let mem=z::<&mut Trace>()+3*z::<Trace>()+z::<*const Trace>()+z::<*mut Trace>()+read.max(write);z::<&Cell<Trace>>()+2*z::<Trace>()+z::<*mut Trace>()+z::<&mut Trace>()+get.max(mem)
}
pub(super) fn request()->u128{
 let get=z::<&UnsafeCell<bool>>()+z::<*const UnsafeCell<bool>>()+z::<*const bool>()+z::<*mut bool>();let cast=z::<*mut bool>()+z::<*mut u8>();let atomic=z::<*mut u8>()+z::<u8>()+z::<Ordering>()+z::<()>()+z::<*mut u8>()+z::<u8>()+z::<()>();let store=z::<&AtomicBool>()+z::<bool>()+z::<Ordering>()+z::<&UnsafeCell<bool>>()+z::<*mut bool>()+z::<*mut u8>()+z::<u8>()+z::<()>();let top=z::<&CancellationState>()+z::<&AtomicBool>()+z::<bool>()+z::<Ordering>()+z::<()>();top+store+get.max(cast).max(atomic)
}
pub(super) fn expected_delta()->u128{
 let args=3*z::<Option<&Cell<Trace>>>()+2*z::<&Cell<Trace>>()+2*z::<u64>()+z::<Option<u64>>()+z::<ErrorCode>()+z::<Error>();let support=cell_replace().max(u128::from(cosmos_foundation::checked_u64_binary_control_cost().unwrap())).max(u128::from(cosmos_foundation::error_new_control_cost().unwrap()));args+before()+after()+2*z::<Count>()+support
}
#[test]
fn complete_trace_and_test_delta_match_u128(){
 let(reset,finish)=lifecycle();for(actual,expected)in[(trace_cost::before(),before()),(trace_cost::after(),after()),(trace_cost::advance(),2*z::<Count>()),(trace_cost::reset(),reset),(trace_cost::finish(),finish),(trace_cost::cell_replace::<Trace>(),cell_replace()),(trace_cost::request(),request())]{assert_eq!(actual.map(u128::from),Some(expected));}
 assert_eq!(super::super::cost::test_delta().map(u128::from),Some(expected_delta()));let(_,_,e0)=super::cost_reference::expected_static();assert_eq!(super::super::cost::test_static_cover().map(u128::from),Some(e0+expected_delta()));let _=z::<R<()>>();
}
