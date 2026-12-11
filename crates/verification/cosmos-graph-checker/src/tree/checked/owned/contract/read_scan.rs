use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_usize_to_u64,checked_u64_to_usize};
use cosmos_index::Position;
use super::{Counts,super::super::{OwnedSourceTreeResult as G,OwnedSourceTreeReader as Reader,OwnedSourceTreeNodeKind as Kind}};
use crate::common::observe;

/// 两Reader只借原G及clone；身份、全部源与全部节点在返回前消费完，O(n)/O(1)。
pub(super) fn with_readers<K>(original:&G<K>,shared:&G<K>,reference:&[u64],token:CancellationToken<'_>)->Result<Counts>{
    let first=original.reader();let first=first?;
    let second=shared.reader();let second=second?;
    let first_ref=&first;let second_ref=&second;
    let identity=check_reader_identity(first_ref,second_ref);identity?;
    let sources=scan_sources(first_ref,reference,token);sources?;
    let nodes=scan_nodes(first_ref,reference,token);nodes
}

/// 同payload的两个实际Reader仍隔离节点和源位置；空域只核节点数，O(1)。
fn check_reader_identity<K>(first:&Reader<'_,K>,second:&Reader<'_,K>)->Result<()>{
    let counted=first.node_count();let count=counted?;
    let nonempty=count!=0;
    if nonempty {
        let located=first.node_position(0);let position=located?;
        let read=second.read_node(position);
        match read {Err(error) if error.code==ErrorCode::ContractMismatch=>{},_=>return Err(Error::new(ErrorCode::InternalInvariantViolation))}
        let located_source=first.source_position(0);let source_position=located_source?;
        let read_source=second.read_source(source_position);
        match read_source {Err(error) if error.code==ErrorCode::ContractMismatch=>{},_=>return Err(Error::new(ErrorCode::InternalInvariantViolation))}
    }
    Ok(())
}

/// 所有原出现序号从0逐段读取；参考独立且只读，O(n)/O(1)，无申请。
pub(super) fn scan_sources<K>(reader:&Reader<'_,K>,reference:&[u64],token:CancellationToken<'_>)->Result<()>{
    let count=reader.source_count();
    let reference_len=reference.len();
    let converted=checked_usize_to_u64(reference_len);
    let reference_count=match converted{Some(value)=>value,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    if count!=reference_count{return Err(Error::new(ErrorCode::CandidateRejected));}
    let mut cursor=0;
    loop{let cursor_ref=&mut cursor;let stepped=source_step(reader,reference,cursor_ref,token);let complete=stepped?;if complete{return Ok(());}}
}

/// 同状态先取消，最多256键；成功比较后才推进，取消保持cursor，O(256)/O(1)。
pub(super) fn source_step<K>(reader:&Reader<'_,K>,reference:&[u64],cursor:&mut usize,token:CancellationToken<'_>)->Result<bool>{
    let observed=observe(token);observed?;
    let mut at=*cursor;let count=reference.len();
    let invalid=at>count;if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=count-at;let long=remaining>256;let chunk=if long{256}else{remaining};let end=at+chunk;
    let mut active=at<end;
    while active{
        let converted=checked_usize_to_u64(at);
        let index=match converted{Some(value)=>value,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
        let located=reader.source_position(index);let position=located?;
        let read=reader.read_source(position);let value=read?;
        let found=reference.get(at);let expected=match found{Some(value)=>*value,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
        let mismatch=value!=expected;if mismatch{return Err(Error::new(ErrorCode::CandidateRejected));}
        at+=1;*cursor=at;active=at<end;
    }
    let complete=at==count;Ok(complete)
}

/// 分段消费每个类型化节点，返回真实叶/分支计数；O(n)/O(1)，无申请。
fn scan_nodes<K>(reader:&Reader<'_,K>,reference:&[u64],token:CancellationToken<'_>)->Result<Counts>{
    let counted=reader.node_count();let count=counted?;
    let mut cursor=0;let mut leaves=0;let mut branches=0;
    loop{let stepped=node_step(reader,reference,count,&mut cursor,&mut leaves,&mut branches,token);let complete=stepped?;
        if complete{let counts=(leaves,branches);return Ok(counts);}}
}

/// 每步至多256节点；叶核对应精确参考，分支消费同Reader孩子编号，O(256)/O(1)。
fn node_step<K>(reader:&Reader<'_,K>,reference:&[u64],count:usize,cursor:&mut usize,leaves:&mut u64,branches:&mut u64,token:CancellationToken<'_>)->Result<bool>{
    let observed=observe(token);observed?;
    let mut at=*cursor;let invalid=at>count;if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=count-at;let long=remaining>256;let chunk=if long{256}else{remaining};let end=at+chunk;let mut active=at<end;
    while active{
        let located=reader.node_position(at);let position=located?;
        let read=reader.read_node(position);let kind=read?;
        match kind{
            Kind::Leaf{source}=>{let checked=read_leaf(reader,reference,source);checked?;*leaves+=1;}
            Kind::Branch{left,right}=>{
                let left_index=left.index();let right_index=right.index();
                let invalid=left_index==right_index||left_index<=at||right_index<=at||left_index>=count||right_index>=count;
                if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}*branches+=1;
            }
        }
        at+=1;*cursor=at;active=at<end;
    }
    let complete=at==count;Ok(complete)
}

/// 叶Position只由当前Reader产生；索引只用于独立参考，不用于重绑，O(1)。
fn read_leaf<K>(reader:&Reader<'_,K>,reference:&[u64],position:Position<'_,K>)->Result<()>{
    let index=position.index();let read=reader.read_source(position);let actual=read?;
    let converted=checked_u64_to_usize(index);
    let index=match converted{Some(value)=>value,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
    let found=reference.get(index);let expected=match found{Some(value)=>*value,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
    let mismatch=actual!=expected;if mismatch{return Err(Error::new(ErrorCode::CandidateRejected));}Ok(())
}
