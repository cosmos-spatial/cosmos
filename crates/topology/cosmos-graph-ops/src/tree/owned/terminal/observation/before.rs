use core::cell::Cell;
use super::{Trace,Phase,Count};
/// 饱和次数转换，O(1)，无资源/共享状态。
pub(super) fn advance(count:Count)->Count{match count{Count::Zero=>Count::One,Count::One|Count::Many=>Count::Many}}
/// 报告前移动局部Cell状态；返回unit，不控制报告或业务。O(1)，无申请/回调/跨线程共享。
pub(in crate::tree::owned::terminal) fn observe_before(cell:&Cell<Trace>){
 let blank=const{Trace::disabled()};let mut state=cell.replace(blank);let phase=state.phase;
 let enabled=match phase{Phase::Disabled=>false,_=>true};
 if enabled{let old_count=state.begins;let new_count=advance(old_count);state.begins=new_count;
  let mut flag=false;let next_phase=match phase{Phase::Armed=>Phase::InReport,Phase::InReport=>{flag=true;state.faults.reentry=flag;Phase::InReport},Phase::Complete=>{flag=true;state.faults.duplicate=flag;Phase::Complete},Phase::Disabled=>Phase::Disabled};state.phase=next_phase;
 }
 let _displaced=cell.replace(state);
}
