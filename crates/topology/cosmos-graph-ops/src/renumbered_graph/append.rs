use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::LoanBuffer;
use super::checked::observe;
/// 完整剩余容量预检后分步追加；不truncate已有前缀，失败只保留实际成功写入。
/// 空输入仍步首取消；最多256项/步，末步无尾观察。O(N)/O(1)，无申请/共享写。
pub(super) fn append_words(input:&[u64],output:&mut LoanBuffer<'_,u64>,cancel:CancellationToken<'_>)->Result<()>{
    let mut operation=observe(cancel);operation?;let length=input.len();let current=output.len();let capacity=output.capacity();let mut invalid=current>capacity;
    if invalid{let error=Error::new(ErrorCode::InternalInvariantViolation);return Err(error);}let remaining=capacity-current;invalid=remaining<length;
    if invalid{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);return Err(error);}
    operation=observe(cancel);operation?;let mut next=0;let next_ref=&mut next;let mut stepped;let mut complete;
    loop{stepped=super::append_step::copy64_step(input,output,next_ref,cancel);complete=stepped?;if complete{break;}}Ok(())
}
/// 完整剩余容量预检后分步追加；不truncate已有前缀，失败只保留实际成功写入。
/// 空输入仍步首取消；最多256项/步，末步无尾观察。O(N)/O(1)，无申请/共享写。
pub(super) fn append_presence_words(input:&[u8],output:&mut LoanBuffer<'_,u64>,cancel:CancellationToken<'_>)->Result<()>{
    let mut operation=observe(cancel);operation?;let length=input.len();let current=output.len();let capacity=output.capacity();let mut invalid=current>capacity;
    if invalid{let error=Error::new(ErrorCode::InternalInvariantViolation);return Err(error);}let remaining=capacity-current;invalid=remaining<length;
    if invalid{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);return Err(error);}
    operation=observe(cancel);operation?;let mut next=0;let next_ref=&mut next;let mut stepped;let mut complete;
    loop{stepped=super::append_step::copy8_step(input,output,next_ref,cancel);complete=stepped?;if complete{break;}}Ok(())
}
