use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,VertexU64PropertyView,PartialVertexU64PropertyView};
use cosmos_index::{Domain,PermutationView};
use cosmos_memory::LoanBuffer;
use crate::checked::observe;

/// 真实构造步骤：前缀三长度必须等于next，只有三个append全部成功才推进。
/// 先取消；游标/前缀破坏IIV。0≤at≤end≤count保证减加增不回绕；空步
/// 也观察，末步无尾观察。O(min(256,count-next))时间/O(1)控制，无申请、
/// 回调或共享写；输入/map借用保持，输出三Loan原生排他，失败只留私有前缀。
pub(super) fn step(domain:&Domain<VertexKind>,map:&PermutationView<'_,'_,'_,'_,VertexKind>,
    old_full:&VertexU64PropertyView<'_,'_,'_>,old_partial:&PartialVertexU64PropertyView<'_,'_,'_,'_>,
    count:usize,next:&mut usize,full:&mut LoanBuffer<'_,u64>,present:&mut LoanBuffer<'_,u8>,partial:&mut LoanBuffer<'_,u64>,cancel:CancellationToken<'_>)->Result<bool>{
    let mut operation=observe(cancel); operation?;
    let mut at=*next; let mut invalid=at>count;
    if invalid {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let mut actual=full.len(); invalid=actual!=at;
    if invalid {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    actual=present.len(); invalid=actual!=at;
    if invalid {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    actual=partial.len(); invalid=actual!=at;
    if invalid {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=count-at; let long_chunk=remaining>256;
    let chunk=if long_chunk {256}else{remaining}; let end=at+chunk;
    let mut active=at<end;
    while active {
        operation=super::vertex_emit::emit(domain,map,old_full,old_partial,at,full,present,partial); operation?;
        at+=1; *next=at; active=at<end;
    }
    let complete=at==count; Ok(complete)
}