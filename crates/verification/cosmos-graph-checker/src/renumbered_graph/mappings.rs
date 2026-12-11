use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_index::{Domain,PermutationView};
use super::checked::{observe,to_usize,to_u64,read64};
/// 核实际双域、精确三片长度，再逐旧序独立比较指定p及最终q。
/// q经真实position/to_new/resolve取得；不以最终存储q构造map。
/// 精确整数，O(n)/O(1)，每步≤256且空步观察，末步无尾轮询，无申请/写入候选。
pub(super) fn check_mapping<K>(old:&Domain<K>,new:&Domain<K>,map:&PermutationView<'_,'_,'_,'_,K>,
    requested:&[u64],stored_p:&[u64],stored_q:&[u64],cancel:CancellationToken<'_>)->Result<()>{
    let mut operation=observe(cancel);operation?;operation=map.check_domains(old,new);operation?;
    let n=old.len();let converted=to_usize(n);let length=converted?;
    let mut actual=requested.len();let mut invalid=actual!=length;if invalid{return Err(Error::new(ErrorCode::CandidateRejected));}
    actual=stored_p.len();invalid=actual!=length;if invalid{return Err(Error::new(ErrorCode::CandidateRejected));}
    actual=stored_q.len();invalid=actual!=length;if invalid{return Err(Error::new(ErrorCode::CandidateRejected));}
    let mut next=0;let next_ref=&mut next;let mut stepped;let mut complete;
    loop{stepped=mapping_step(old,new,map,requested,stored_p,stored_q,length,next_ref,cancel);complete=stepped?;if complete{break;}}
    Ok(())
}
/// 私有连续游标前件；每项两个精确等式成功才推进，不复用Producer覆盖状态。
pub(super) fn mapping_step<K>(old:&Domain<K>,new:&Domain<K>,map:&PermutationView<'_,'_,'_,'_,K>,
    requested:&[u64],stored_p:&[u64],stored_q:&[u64],length:usize,next:&mut usize,cancel:CancellationToken<'_>)->Result<bool>{
    let operation=observe(cancel);operation?;let mut at=*next;let invalid=at>length;
    if invalid{let error=Error::new(ErrorCode::InternalInvariantViolation);return Err(error);}
    let remaining=length-at;let chunk=core::cmp::min(256,remaining);let end=at+chunk;
    let mut active=at<end;let mut numeric;let mut request_value;let mut stored_value;let mut old_index;let mut new_index;
    let mut old_result;let mut old_position;let mut new_result;let mut new_position;
    while active{
        numeric=read64(requested,at);request_value=numeric?;numeric=read64(stored_p,at);stored_value=numeric?;
        if request_value!=stored_value{let error=Error::new(ErrorCode::CandidateRejected);return Err(error);}
        numeric=to_u64(at);old_index=numeric?;old_result=old.position(old_index);old_position=old_result?;
        new_result=map.to_new(old_position);new_position=new_result?;numeric=new.resolve(new_position);new_index=numeric?;
        numeric=read64(stored_q,at);stored_value=numeric?;
        if new_index!=stored_value{let error=Error::new(ErrorCode::CandidateRejected);return Err(error);}
        at+=1;*next=at;active=at<end;
    }
    let complete=at==length;Ok(complete)
}
