use cosmos_foundation::{Error,ErrorCode,Result};
use cosmos_graph_checker::{OwnedSourceTreeResult,OwnedSourceTreeReader};
use super::types::{LifetimeKind,Words};
/// 只从同一真实Reader依次读三个occurrence；不借原输入、不复制全扫描。
/// 固定O(1)，位置在helper返回前结束，无申请/写入。
pub(super) fn read_three(result:&OwnedSourceTreeResult<LifetimeKind>)->Result<Words>{
 let requested=result.reader();let reader=match requested{Ok(matched)=>matched,Err(error)=>return Err(error)};let reader_ref=&reader;
 let count=reader_ref.source_count();let valid=count==3;
 if !valid{let code=ErrorCode::CandidateRejected;let error=Error::new(code);return Err(error);}
 let first_result=read_at(reader_ref,0);let first=match first_result{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let second_result=read_at(reader_ref,1);let second=match second_result{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let third_result=read_at(reader_ref,2);let third=match third_result{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let words=[first,second,third];Ok(words)
}
/// 实际Source签发位置后读取同源值；O(1)，不伪造或重绑Position，无申请。
fn read_at(reader:&OwnedSourceTreeReader<'_,LifetimeKind>,index:u64)->Result<u64>{
 let positioned=reader.source_position(index);let position=match positioned{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let read=reader.read_source(position);read
}
