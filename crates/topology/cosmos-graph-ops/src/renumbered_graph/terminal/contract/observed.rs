//! 私有通道只保存本次首条可靠事实；真实成功与实际申请失败分别验证。
use cosmos_foundation::{CancellationToken,Error,ErrorCode};
use cosmos_diagnostics::*;
use cosmos_runtime::ResourceLedger;
use super::super::{raw::RawGraphInputs,planning::{workspace_plan,dynamic_bound}};
use super::super::super::{observed::record_first_failure,observed_input::endpoint_input};
fn raw<'a>(offsets:&'a[u64])->RawGraphInputs<'a>{RawGraphInputs{n:0,r:7,sources:&[],targets:&[],p_v:&[],p_e:&[],vertex_full:&[],vertex_present:&[],vertex_partial:&[],edge_full:&[],edge_present:&[],edge_partial:&[],vertex_origin_offsets:offsets,vertex_origin_targets:&[],edge_origin_offsets:offsets,edge_origin_targets:&[],edge_vertex_targets:&[],vertex_edge_present:&[],vertex_edge_targets:&[]}}
#[test]
fn fresh_slot_success_and_first_failure_are_preserved(){
 let offsets=[0];let raw=raw(&offsets);let exit=super::super::cost::terminal_control_cost().unwrap();let d=dynamic_bound(&workspace_plan(0,0,0,0).unwrap()).unwrap();let ledger=ResourceLedger::new(0,exit,exit+d,exit+d).unwrap();let mut slot=None;
 let prepared=super::super::inputs::prepare_inputs_for_terminal(&raw,&ledger,CancellationToken::empty(),&mut slot).unwrap();assert!(slot.is_none());drop(prepared);ledger.seal().unwrap();
 record_first_failure(&mut slot,Module::Index,Site::Construction,Position::Unavailable,Trigger::Unavailable,endpoint_input(11,2,3),NumberFact::Unavailable);
 record_first_failure(&mut slot,Module::Runtime,Site::Cleanup,Position::GraphEdge(99),Trigger::CandidateCheck,Input::NotApplicable,NumberFact::Known(99));
 let note=slot.unwrap();assert_eq!(note.module,Module::Index);assert_eq!(note.site,Site::Construction);assert_eq!(note.position,Position::Unavailable);assert_eq!(note.input,endpoint_input(11,2,3));assert_eq!(note.current_request,NumberFact::Unavailable);
}
#[test]
fn allocation_bytes_and_unavailable_prepare_request_are_exact(){
 let offsets=[0];let raw=raw(&offsets);let exit=super::super::cost::terminal_control_cost().unwrap();let ledger=ResourceLedger::new(0,exit,exit,exit).unwrap();let mut slot=None;
 let error=match super::super::inputs::prepare_inputs_for_terminal(&raw,&ledger,CancellationToken::empty(),&mut slot){Err(error)=>error,Ok(prepared)=>{drop(prepared);panic!("必须真实拒绝最终块申请")}};assert_eq!(error,Error::new(ErrorCode::BudgetExceeded));ledger.seal().unwrap();
 let bytes=cosmos_graph_schema::DirectedRenumberedGraphLayout::new(0,0,0,0).unwrap().allocation_layout().allocation_bytes();let note=slot.unwrap();assert_eq!(note.current_request,NumberFact::Known(bytes));assert_eq!(note.trigger,Trigger::AllocationRequest{bytes:NumberFact::Known(bytes)});
 // 预留足够f+2o构造峰值，却不足f+c；真实失败只能发生于共享准备阶段。
 let offset_bytes=cosmos_memory::BufferLayout::<u64>::for_capacity(1).unwrap().allocation_bytes();let control_bytes=cosmos_memory::SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes();assert!(control_bytes>2*offset_bytes);
 let construction=bytes.checked_add(offset_bytes.checked_add(offset_bytes).unwrap()).unwrap();let reserve=exit.checked_add(construction).unwrap();let ledger=ResourceLedger::new(0,exit,reserve,reserve).unwrap();let mut slot=None;
 let error=match super::super::inputs::prepare_inputs_for_terminal(&raw,&ledger,CancellationToken::empty(),&mut slot){Err(error)=>error,Ok(prepared)=>{drop(prepared);panic!("必须真实拒绝共享准备")}};assert_eq!(error,Error::new(ErrorCode::BudgetExceeded));let snapshot=ledger.snapshot();assert_eq!(snapshot.used,exit);assert_eq!(snapshot.pending,0);ledger.seal().unwrap();
 let unavailable=slot.expect("真实try_prepare_for失败必须记录本层事实");assert_eq!(unavailable.current_request,NumberFact::Unavailable);assert_eq!(unavailable.trigger,Trigger::Unavailable);assert_eq!(unavailable.site,Site::Commit);assert_eq!(unavailable.module,Module::GraphChecker);
}
