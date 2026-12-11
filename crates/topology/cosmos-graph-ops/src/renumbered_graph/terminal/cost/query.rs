//! E=A+max(K,C_O')，独立静态E0先覆盖查询本身和所有错误返回。
use cosmos_foundation::{Error,ErrorCode,Result};
use super::support::{static_parts,TERMINAL_STATIC_SUPPORTED};
/// 只读取同一const A/K源；业务报价失败原错返回，不将E0填作完整E；O(1)，无申请。
pub(in crate::renumbered_graph::terminal) fn terminal_control_cost()->Result<u64>{
 let _static_supported=const{TERMINAL_STATIC_SUPPORTED};
 let held=const{match static_parts(){Some((a,_,_))=>a,None=>panic!("已强制图静态支持")}};
 let static_peak=const{match static_parts(){Some((_,k,_))=>k,None=>panic!("已强制图静态支持")}};
 let quoted=crate::directed_renumbered_graph_operation_control_cost();let child=match quoted{Ok(matched_child)=>matched_child,Err(query_error)=>return Err(query_error)};
 let larger=child>static_peak;let peak=if larger{child}else{static_peak};let checked=held.checked_add(peak);
 match checked{None=>{let size_code=ErrorCode::RepresentationCapacityExceeded;let size_error=Error::new(size_code);Err(size_error)},Some(matched_total)=>{
  #[cfg(not(test))]{Ok(matched_total)}
  #[cfg(test)]{
   let delta=const{match test_delta(){Some(value)=>value,None=>panic!("图测试观察静态支持未知")}};let checked_test=matched_total.checked_add(delta);
   match checked_test{Some(matched_test_total)=>Ok(matched_test_total),None=>{let capacity_code=ErrorCode::RepresentationCapacityExceeded;let capacity_error=Error::new(capacity_code);Err(capacity_error)}}
  }
 }}
}

#[cfg(test)]
pub(in crate::renumbered_graph::terminal) const fn test_delta()->Option<u64>{
 use core::cell::Cell;use super::arithmetic::{s,sum,maximum};use super::super::contract::{trace::Trace,trace_cost};
 let args=sum(&[(3,s::<Option<&Cell<Trace>>>()),(2,s::<&Cell<Trace>>()),(2,s::<u64>()),(1,s::<Option<u64>>()),(1,s::<ErrorCode>()),(1,s::<Error>())]);
 sum(&[(1,args),(1,trace_cost::before()),(1,trace_cost::after()),(1,trace_cost::advance()),(1,maximum(&[trace_cost::cell_replace::<Trace>(),cosmos_foundation::checked_u64_binary_control_cost(),cosmos_foundation::error_new_control_cost()]))])
}
#[cfg(test)]
pub(in crate::renumbered_graph::terminal) const fn test_static_cover()->Option<u64>{match (static_parts(),test_delta()){(Some((_,_,e0)),Some(delta))=>e0.checked_add(delta),_=>None}}
