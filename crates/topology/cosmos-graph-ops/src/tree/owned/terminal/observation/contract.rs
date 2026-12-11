use core::cell::Cell;
use cosmos_foundation::{Error,ErrorCode};
use cosmos_diagnostics::*;
use super::{Trace,Expected,reset,finish,observe_before,observe_after,kinds::ProbeKind};
// 普通测试边界的两份完整合成值；逐字段可区分，不要求Facts具备Clone。
const FIRST_FACTS:TerminalFailureFacts=TerminalFailureFacts{original:ErrorFacts{error:Error{code:ErrorCode::Cancelled,stage:None,input_index:None},stage_if_absent:MissingFact::Unavailable,index_if_absent:MissingFact::NotApplicable},operation:Operation::SourceTree,module:Module::GraphOps,site:Site::Commit,position:Position::NotApplicable,trigger:Trigger::NotApplicable,input:Input::Unavailable,resource:Resource::Unavailable,publication:Publication::NotPublished,cleanup:Cleanup::Completed};
const SECOND_FACTS:TerminalFailureFacts=TerminalFailureFacts{original:ErrorFacts{error:Error{code:ErrorCode::InternalInvariantViolation,stage:None,input_index:Some(7)},stage_if_absent:MissingFact::NotApplicable,index_if_absent:MissingFact::Unavailable},operation:Operation::GraphRenumbering,module:Module::Runtime,site:Site::ResultRead,position:Position::ResultIndex(7),trigger:Trigger::CandidateCheck,input:Input::NotApplicable,resource:Resource::NotApplicable,publication:Publication::Unavailable,cleanup:Cleanup::NoStorageAcquired};
/// 合成Facts只验证局部观察协议，真实报告证据另由四阶段宿主承担。
fn probe(kind:ProbeKind,first:TerminalFailureFacts,second:TerminalFailureFacts)->Trace{
 let _cover:u64=const{match super::cost::probe_control(){Some(value)=>value,None=>panic!("SOURCE_TREE_OBSERVER_STATIC_UNSUPPORTED")}};
 let cell:Cell<Trace>=const{Cell::new(Trace::disabled())};let cell_ref=&cell;let first_outcome=const{ReportOutcome::SuppressedCancellation};let second_outcome=const{ReportOutcome::NotFormed{detailed:FormationFailure::RequiredCapacity,simplified:FormationFailure::StorageInvariant}};
 let mut previous=reset(cell_ref);let expected=Expected::OneReport;
 let result=match kind{
 ProbeKind::Duplicate=>{observe_before(cell_ref);observe_after(cell_ref,first,first_outcome);observe_before(cell_ref);observe_after(cell_ref,second,second_outcome);finish(cell_ref,expected)},
 ProbeKind::Reentry=>{observe_before(cell_ref);observe_before(cell_ref);observe_after(cell_ref,first,first_outcome);observe_after(cell_ref,second,second_outcome);finish(cell_ref,expected)},
 ProbeKind::FinishTwice=>{observe_before(cell_ref);observe_after(cell_ref,first,first_outcome);previous=finish(cell_ref,expected);finish(cell_ref,expected)},
 ProbeKind::ResetArmed=>{previous=reset(cell_ref);finish(cell_ref,Expected::ZeroReports)}
 };let _=previous;result
}
#[test]
fn finite_observer_protocol_failures_keep_first_record(){
 assert_ne!(FIRST_FACTS,SECOND_FACTS);
 let duplicate=probe(ProbeKind::Duplicate,FIRST_FACTS,SECOND_FACTS);assert!(duplicate.faults.duplicate);
 let duplicate_record=duplicate.record.expect("Duplicate必须保留首条完整记录");assert_eq!(duplicate_record.facts,FIRST_FACTS);assert_eq!(duplicate_record.outcome,ReportOutcome::SuppressedCancellation);
 let reentry=probe(ProbeKind::Reentry,FIRST_FACTS,SECOND_FACTS);assert!(reentry.faults.reentry);
 let reentry_record=reentry.record.expect("Reentry必须保留首条完整记录");assert_eq!(reentry_record.facts,FIRST_FACTS);assert_eq!(reentry_record.outcome,ReportOutcome::SuppressedCancellation);
 let repeated=probe(ProbeKind::FinishTwice,FIRST_FACTS,SECOND_FACTS);assert!(repeated.faults.finish);
 let reset=probe(ProbeKind::ResetArmed,FIRST_FACTS,SECOND_FACTS);assert!(reset.faults.reset);
}

#[test]
fn complete_observer_lifecycle_and_probe_costs(){
 fn z<T>()->u128{core::mem::size_of::<T>()as u128}
 fn w(a:&[(u128,u128)])->u128{a.iter().try_fold(0_u128,|t,(k,v)|t.checked_add(k.checked_mul(*v)?)).unwrap()}
 let reset=w(&[(1,z::<&Cell<Trace>>()),(5,z::<Trace>()),(1,z::<&Trace>()),(1,z::<super::Phase>()),(2,z::<bool>())]);
 let finish=w(&[(1,z::<&Cell<Trace>>()),(1,z::<Expected>()),(3,z::<Trace>()),(1,z::<super::Phase>()),(2,z::<bool>())]);
 let probe=w(&[(1,z::<ProbeKind>()),(2,z::<TerminalFailureFacts>()),(1,z::<u64>()),(1,z::<Cell<Trace>>()),(1,z::<&Cell<Trace>>()),(2,z::<ReportOutcome>()),(3,z::<Trace>()),(1,z::<Expected>()),(1,z::<()>() )]);
 assert_eq!(super::cost::reset().map(u128::from),Some(reset));assert_eq!(super::cost::finish().map(u128::from),Some(finish));assert_eq!(super::cost::probe().map(u128::from),Some(probe));
 let advance=w(&[(2,z::<super::Count>())]);assert_eq!(super::cost::advance().map(u128::from),Some(advance));
 let before=w(&[(1,z::<&Cell<Trace>>()),(3,z::<Trace>()),(2,z::<super::Phase>()),(2,z::<super::Count>()),(2,z::<bool>()),(1,z::<()>() )]);
 let after=w(&[(1,z::<&Cell<Trace>>()),(1,z::<TerminalFailureFacts>()),(1,z::<ReportOutcome>()),(1,z::<super::ReportCapture>()),(3,z::<Trace>()),(2,z::<super::Phase>()),(2,z::<super::Count>()),(4,z::<bool>()),(1,z::<&Option<super::ReportCapture>>()),(1,z::<&super::ReportCapture>()),(1,z::<Option<super::ReportCapture>>()),(1,z::<()>() )]);
 let get=w(&[(1,z::<&core::cell::UnsafeCell<Trace>>()),(1,z::<*const core::cell::UnsafeCell<Trace>>()),(1,z::<*const Trace>()),(1,z::<*mut Trace>())]);
 let read=w(&[(1,z::<*const Trace>()),(1,z::<Trace>())]);let write=w(&[(1,z::<*mut Trace>()),(1,z::<Trace>()),(1,z::<()>() )]);
 let mem=w(&[(1,z::<&mut Trace>()),(3,z::<Trace>()),(1,z::<*const Trace>()),(1,z::<*mut Trace>()),(1,read.max(write))]);
 let replace=w(&[(1,z::<&Cell<Trace>>()),(2,z::<Trace>()),(1,z::<*mut Trace>()),(1,z::<&mut Trace>()),(1,get.max(mem))]);
 assert_eq!(super::cost::probe_control().map(u128::from),Some(w(&[(1,probe),(1,before),(1,after),(1,reset),(1,finish),(1,replace.max(advance))])));
}
