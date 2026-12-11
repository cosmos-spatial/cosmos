//! 测试观察器完整父和标准Cell/原子链；全部仅const。
use core::{cell::{Cell,UnsafeCell},sync::atomic::{AtomicBool,Ordering}};
use cosmos_foundation::CancellationState as State;
use cosmos_diagnostics::{TerminalFailureFacts,ReportOutcome};
use super::{Trace,ReportCapture,Count,Phase,Expected};
use super::super::cost::arithmetic::{s,sum,maximum};
/// 合成状态探针的完整调用者；只用于设施测试，不执行report。
pub(super) const fn probe()->Option<u64>{sum(&[(1,s::<super::kinds::ProbeKind>()),(2,s::<TerminalFailureFacts>()),(1,s::<u64>()),(1,s::<Cell<Trace>>()),(1,s::<&Cell<Trace>>()),(2,s::<ReportOutcome>()),(3,s::<Trace>()),(1,s::<Expected>()),(1,s::<()>() )])}
pub(super) const fn probe_control()->Option<u64>{sum(&[(1,probe()),(1,before()),(1,after()),(1,reset()),(1,finish()),(1,maximum(&[cell_replace::<Trace>(),advance()]))])}
pub(in crate::tree::owned::terminal) const fn advance()->Option<u64>{sum(&[(2,s::<Count>())])}
pub(in crate::tree::owned::terminal) const fn before()->Option<u64>{sum(&[(1,s::<&Cell<Trace>>()),(3,s::<Trace>()),(2,s::<Phase>()),(2,s::<Count>()),(2,s::<bool>()),(1,s::<()>())])}
pub(in crate::tree::owned::terminal) const fn after()->Option<u64>{sum(&[(1,s::<&Cell<Trace>>()),(1,s::<TerminalFailureFacts>()),(1,s::<ReportOutcome>()),(1,s::<ReportCapture>()),(3,s::<Trace>()),(2,s::<Phase>()),(2,s::<Count>()),(4,s::<bool>()),(1,s::<&Option<ReportCapture>>()),(1,s::<&ReportCapture>()),(1,s::<Option<ReportCapture>>()),(1,s::<()>())])}
pub(in crate::tree::owned::terminal) const fn reset()->Option<u64>{sum(&[(1,s::<&Cell<Trace>>()),(5,s::<Trace>()),(1,s::<&Trace>()),(1,s::<Phase>()),(2,s::<bool>())])}
pub(in crate::tree::owned::terminal) const fn finish()->Option<u64>{sum(&[(1,s::<&Cell<Trace>>()),(1,s::<Expected>()),(3,s::<Trace>()),(1,s::<Phase>()),(2,s::<bool>())])}
/// Cell::replace标准链按完整参数/返回移动，不调用Cell::get或要求Copy。
pub(in crate::tree::owned::terminal) const fn cell_replace<T>()->Option<u64>{
 let get=sum(&[(1,s::<&UnsafeCell<T>>()),(1,s::<*const UnsafeCell<T>>()),(1,s::<*const T>()),(1,s::<*mut T>())]);
 let read=sum(&[(1,s::<*const T>()),(1,s::<T>())]);let write=sum(&[(1,s::<*mut T>()),(1,s::<T>()),(1,s::<()>() )]);
 let mem=sum(&[(1,s::<&mut T>()),(3,s::<T>()),(1,s::<*const T>()),(1,s::<*mut T>()),(1,maximum(&[read,write]))]);
 sum(&[(1,s::<&Cell<T>>()),(2,s::<T>()),(1,s::<*mut T>()),(1,s::<&mut T>()),(1,maximum(&[get,mem]))])
}
/// 固定Relaxed request_cancel完整标准链，不执行裸指针或机器栈推断。
pub(in crate::tree::owned::terminal) const fn request()->Option<u64>{
 let get=sum(&[(1,s::<&UnsafeCell<bool>>()),(1,s::<*const UnsafeCell<bool>>()),(1,s::<*const bool>()),(1,s::<*mut bool>())]);
 let cast=sum(&[(1,s::<*mut bool>()),(1,s::<*mut u8>())]);
 let intrinsic=sum(&[(1,s::<*mut u8>()),(1,s::<u8>()),(1,s::<()>() )]);
 let helper=sum(&[(1,s::<*mut u8>()),(1,s::<u8>()),(1,s::<Ordering>()),(1,s::<()>() )]);
 let helper_chain=sum(&[(1,helper),(1,intrinsic)]);
 let store=sum(&[(1,s::<&AtomicBool>()),(1,s::<bool>()),(1,s::<Ordering>()),(1,s::<&UnsafeCell<bool>>()),(1,s::<*mut bool>()),(1,s::<*mut u8>()),(1,s::<u8>()),(1,s::<()>() )]);
 let stored=sum(&[(1,store),(1,maximum(&[get,cast,helper_chain]))]);
 let req=sum(&[(1,s::<&State>()),(1,s::<&AtomicBool>()),(1,s::<bool>()),(1,s::<Ordering>()),(1,s::<()>() )]);
 sum(&[(1,req),(1,stored)])
}
