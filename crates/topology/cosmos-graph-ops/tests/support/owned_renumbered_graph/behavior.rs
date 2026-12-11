use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_checker::DirectedRenumberedGraphResult;
use cosmos_runtime::LedgerState;
use super::fixtures;
fn error<T>(result:Result<T>,code:ErrorCode){match result{Err(actual)=>assert_eq!(actual,Error::new(code)),Ok(_)=>panic!("预期具名错误")}}
fn result(input:fixtures::Input)->DirectedRenumberedGraphResult{let state=CancellationState::new();let(out,snap)=input.run(0,&state).unwrap();assert_eq!(snap.state,LedgerState::ClosedWithResult);match out{Ok(value)=>value,Err(e)=>panic!("生产失败：{e:?}")}}

#[test]
fn rich_graph_all_declarations_survive_input_ledger_and_share(){
    let shared={let input=fixtures::rich();let state=CancellationState::new();let(out,snap)=input.run(0,&state).unwrap();assert_eq!(snap.pending,0);let value=out.unwrap_or_else(|e|panic!("{e:?}"));value.try_share(CancellationToken::empty()).unwrap()};
    super::read_rich::assert_rich(&shared);
}

#[test]
fn reader_boundaries_and_actual_identity_precede_none_and_occurrence(){
    let value=result(fixtures::rich());let a=value.reader(CancellationToken::empty()).unwrap();let b=value.reader(CancellationToken::empty()).unwrap();
    for old in [4,u64::MAX]{error(a.new_vertex_from_old_ordinal(old),ErrorCode::ResultIndexOutOfRange);error(a.new_edge_from_old_ordinal(old),ErrorCode::ResultIndexOutOfRange);}
    for i in 0..4{let v=a.source().vertex_domain().position(i).unwrap();let e=a.source().edge_domain().position(i).unwrap();
        for occurrence in [a.vertex_origin_count(v).unwrap(),u64::MAX]{error(a.vertex_origin_at(v,occurrence),ErrorCode::ResultIndexOutOfRange);}
        for occurrence in [a.edge_origin_count(e).unwrap(),u64::MAX]{error(a.edge_origin_at(e,occurrence),ErrorCode::ResultIndexOutOfRange);}
        for occurrence in [a.out_edge_count(v).unwrap(),u64::MAX]{error(a.out_edge_at(v,occurrence),ErrorCode::ResultIndexOutOfRange);}
        error(b.vertex_full(v),ErrorCode::ContractMismatch);error(b.vertex_partial(v),ErrorCode::ContractMismatch);error(b.vertex_edge_reference(v),ErrorCode::ContractMismatch);
        error(b.edge_full(e),ErrorCode::ContractMismatch);error(b.edge_partial(e),ErrorCode::ContractMismatch);error(b.edge_vertex_reference(e),ErrorCode::ContractMismatch);
        error(b.old_vertex_ordinal(v),ErrorCode::ContractMismatch);error(b.old_edge_ordinal(e),ErrorCode::ContractMismatch);
        error(b.vertex_origin_count(v),ErrorCode::ContractMismatch);error(b.edge_origin_count(e),ErrorCode::ContractMismatch);error(b.out_edge_count(v),ErrorCode::ContractMismatch);
        error(b.vertex_origin_at(v,u64::MAX),ErrorCode::ContractMismatch);error(b.edge_origin_at(e,u64::MAX),ErrorCode::ContractMismatch);error(b.out_edge_at(v,u64::MAX),ErrorCode::ContractMismatch);
    }
}

#[test]
fn empty_and_isolated_domains_remain_complete(){
    for r in [0,5,u64::MAX]{let value=result(fixtures::empty(r));let reader=value.reader(CancellationToken::empty()).unwrap();assert_eq!(reader.originals().len(),r);assert_eq!(reader.source().vertex_domain().len(),0);
        for old in [0,u64::MAX]{error(reader.new_vertex_from_old_ordinal(old),ErrorCode::ResultIndexOutOfRange);error(reader.new_edge_from_old_ordinal(old),ErrorCode::ResultIndexOutOfRange);}}
    let value=result(fixtures::isolated());let reader=value.reader(CancellationToken::empty()).unwrap();
    for i in 0..3{let v=reader.source().vertex_domain().position(i).unwrap();assert!(reader.vertex_edge_reference(v).unwrap().is_none());assert_eq!(reader.out_edge_count(v).unwrap(),0);error(reader.out_edge_at(v,0),ErrorCode::ResultIndexOutOfRange);error(reader.vertex_origin_at(v,0),ErrorCode::ResultIndexOutOfRange);}
}

#[test]
fn full_257_item_path_and_public_cancellation(){
    let value=result(fixtures::long());let token=CancellationToken::empty();let reader=value.reader(token).unwrap();let v=reader.new_vertex_from_old_ordinal(256).unwrap();assert_eq!(reader.source().vertex_domain().resolve(v).unwrap(),255);assert_eq!(reader.vertex_full(v).unwrap(),256);
    let state=CancellationState::new();state.request_cancel();error(value.reader(state.token()),ErrorCode::Cancelled);error(value.try_share(state.token()),ErrorCode::Cancelled);error(fixtures::rich().run(0,&state),ErrorCode::Cancelled);
}
