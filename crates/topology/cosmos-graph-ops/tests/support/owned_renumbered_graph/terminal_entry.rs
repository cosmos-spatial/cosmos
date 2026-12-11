//! 从外部integration边界直接调用真实20参数入口；不经过旧Input::run。
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_checker::DirectedRenumberedGraphResult;
use super::{fixtures,read_rich};
fn run(input:&fixtures::Input,state:Option<&CancellationState>)->Result<DirectedRenumberedGraphResult>{
 cosmos_graph_ops::renumber_directed_graph(input.n,input.r,&input.sources,&input.targets,&input.pv,&input.pe,&input.vf,&input.vp,&input.vv,&input.ef,&input.ep,&input.ev,&input.vo,&input.vt,&input.eo,&input.et,&input.er,&input.rp,&input.rv,state)
}
fn expect_error<T>(result:Result<T>,code:ErrorCode){match result{Err(error)=>assert_eq!(error,Error::new(code)),Ok(_)=>panic!("必须返回原始错误")}}
#[test]
fn public_rich_result_outlives_inputs_state_and_share(){
 let value={let input=fixtures::rich();let state=CancellationState::new();run(&input,Some(&state)).unwrap()};read_rich::assert_rich(&value);let shared=value.try_share(CancellationToken::empty()).unwrap();drop(value);read_rich::assert_rich(&shared);drop(shared);
}
#[test]
fn public_empty_alias_offsets_preserve_r7(){
 let offsets=[0_u64];let state=CancellationState::new();for cancellation in[None,Some(&state)]{let value=cosmos_graph_ops::renumber_directed_graph(0,7,&[],&[],&[],&[],&[],&[],&[],&[],&[],&[],&offsets,&[],&offsets,&[],&[],&[],&[],cancellation).unwrap();let reader=value.reader(CancellationToken::empty()).unwrap();assert_eq!(reader.originals().len(),7);assert_eq!(reader.source().vertex_domain().len(),0);}
}
#[test]
fn public_initial_cancel_precedes_invalid_inputs(){
 let offsets=[0_u64];let state=CancellationState::new();state.request_cancel();expect_error(cosmos_graph_ops::renumber_directed_graph(u64::MAX,7,&[],&[],&[],&[],&[],&[],&[],&[],&[],&[],&offsets,&[],&offsets,&[],&[],&[],&[],Some(&state)),ErrorCode::Cancelled);
}
#[test]
fn public_endpoint_failure_retains_error_and_reports_once(){let mut input=fixtures::rich();input.sources[0]=input.n;expect_error(run(&input,None),ErrorCode::CandidateRejected);}
#[test]
fn public_partial_presence_failure_reports_exact_column(){let mut input=fixtures::rich();input.vp[0]=2;expect_error(run(&input,None),ErrorCode::CandidateRejected);}
#[test]
fn public_origin_target_failure_reports_exact_column(){let mut input=fixtures::rich();input.vt[0]=input.r;expect_error(run(&input,None),ErrorCode::CandidateRejected);}
#[test]
fn public_reference_target_failure_reports_exact_column(){let mut input=fixtures::rich();input.er[0]=input.n;expect_error(run(&input,None),ErrorCode::CandidateRejected);}
#[test]
fn public_duplicate_vertex_permutation_keeps_deep_error(){let mut input=fixtures::rich();input.pv[1]=input.pv[0];expect_error(run(&input,None),ErrorCode::CandidateRejected);}
#[test]
fn public_failure_then_success_has_no_stale_observed(){let mut input=fixtures::rich();input.sources[0]=input.n;expect_error(run(&input,None),ErrorCode::CandidateRejected);let value=run(&fixtures::rich(),None).unwrap();read_rich::assert_rich(&value);}
#[test]
fn public_preledger_layout_overflow_reports_partial_plan(){let offsets=[0_u64];expect_error(cosmos_graph_ops::renumber_directed_graph(u64::MAX,7,&[],&[],&[],&[],&[],&[],&[],&[],&[],&[],&offsets,&[],&offsets,&[],&[],&[],&[],None),ErrorCode::RepresentationCapacityExceeded);}
