use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_index::{Domain,PermutationView};
use cosmos_memory::LoanBuffer;
use super::checked::{observe,to_usize,to_u64};
/// 仅V/E实例化；从真实旧位置经map到真实新域resolve后序列化q，不借私有表。
/// 全域/剩余容量预检，空步也观察取消；O(n)/O(1)，无申请/共享写。
pub(super) fn append_inverse<K>(old:&Domain<K>,new:&Domain<K>,map:&PermutationView<'_,'_,'_,'_,K>,output:&mut LoanBuffer<'_,u64>,cancel:CancellationToken<'_>)->Result<()>{
    let mut operation=observe(cancel);operation?;operation=map.check_domains(old,new);operation?;
    let n=old.len();let converted=to_usize(n);let length=converted?;let current=output.len();let capacity=output.capacity();let mut invalid=current>capacity;
    if invalid{let error=Error::new(ErrorCode::InternalInvariantViolation);return Err(error);}let remaining=capacity-current;invalid=remaining<length;
    if invalid{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);return Err(error);}operation=observe(cancel);operation?;
    let mut next=0;let next_ref=&mut next;let mut stepped;let mut complete;
    loop{stepped=inverse_step(old,new,map,output,length,next_ref,cancel);complete=stepped?;if complete{break;}}Ok(())
}
/// 每步先取消，最多256个真实position转换；成功append才推进，末步无尾观察。
pub(super) fn inverse_step<K>(old:&Domain<K>,new:&Domain<K>,map:&PermutationView<'_,'_,'_,'_,K>,output:&mut LoanBuffer<'_,u64>,length:usize,next:&mut usize,cancel:CancellationToken<'_>)->Result<bool>{
    let mut operation=observe(cancel);operation?;let mut at=*next;let invalid=at>length;
    if invalid{let error=Error::new(ErrorCode::InternalInvariantViolation);return Err(error);}let remaining=length-at;let chunk=core::cmp::min(256,remaining);let end=at+chunk;
    let mut active=at<end;let mut numeric;let mut old_index;let mut new_index;let mut old_result;let mut old_position;let mut new_result;let mut new_position;
    while active{numeric=to_u64(at);old_index=numeric?;old_result=old.position(old_index);old_position=old_result?;
        new_result=map.to_new(old_position);new_position=new_result?;numeric=new.resolve(new_position);new_index=numeric?;operation=output.append(new_index);operation?;
        at+=1;*next=at;active=at<end;}
    let complete=at==length;Ok(complete)
}
