use core::cell::Cell;
use super::{Trace,Phase,Expected};
/// 仅Disabled可正常Armed，完整旧值返回不丢记录；O(1)，无申请或全局状态。
pub(in crate::tree::owned::terminal) fn reset(cell:&Cell<Trace>)->Trace{
 let blank=const{Trace::disabled()};let previous=cell.replace(blank);let previous_ref=&previous;let phase=previous_ref.phase;
 let clean=match phase{Phase::Disabled=>true,_=>false};let invalid=!clean;
 let mut armed=const{Trace{phase:Phase::Armed,..Trace::disabled()}};armed.faults.reset=invalid;
 let _displaced=cell.replace(armed);previous
}
/// 取出完整记录后复位为Disabled；未完成/重复finish只记协议故障。O(1)，无申请。
pub(in crate::tree::owned::terminal) fn finish(cell:&Cell<Trace>,expected:Expected)->Trace{
 let blank=const{Trace::disabled()};let mut state=cell.replace(blank);let phase=state.phase;
 let good=match expected{Expected::ZeroReports=>match phase{Phase::Armed=>true,_=>false},Expected::OneReport=>match phase{Phase::Complete=>true,_=>false}};
 let flag=!good;if flag{state.faults.finish=true;}state
}
