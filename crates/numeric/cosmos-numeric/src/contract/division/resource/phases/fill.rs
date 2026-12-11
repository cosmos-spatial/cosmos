//! fill阶段的真实受测段；断言和取消请求只在调用段之间。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};

/// 单owner完整D保持到实际释放，取消后立即结束，不消费或恢复半成品。
/// 内部段≤256字/对，整体初始化O(target)，控制额外O(1)，无共享可写状态/借用逃逸。
pub(super) fn run_fill(ledger:&ResourceLedger,layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout); let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan(); let layout_ref=&layout; let target=layout_ref.capacity(); let too_small=target<=256;
    if too_small {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let fill_first=&mut loan; let mut filled=fill_first.fill_to(256,u32::MAX,cancel); match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_before=&loan; let len_before=read_before.len(); assert_eq!(len_before,256);
    state.request_cancel(); let fill_second=&mut loan; filled=fill_second.fill_to(target,u32::MAX,cancel);
    let read_after=&loan; let len_after=read_after.len(); assert_eq!(len_after,256);
    match filled {Err(error)=>Err(error),Ok(())=>panic!("初始化取消不得完成")}
}
