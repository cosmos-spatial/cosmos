//! 部分初始化后取消；不进入数学清零或乘法。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::NaturalCapacity;
/// 固定驱动target>256；真实fill256个MAX后请求同state取消，第二fill不推进。
/// 参数/跨调用槽对应H_phase_fill，无回调或单次生产调用内调度。完整D直到owner
/// 实际归还才退账；失败不交值。O(target)空间/额外O(1)控制，清理不分配。
pub(super) fn run_fill(ledger:&ResourceLedger,capacity:&NaturalCapacity,layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout);
    let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan(); let target=capacity.limb_capacity();
    assert!(target>256);
    let fill_first=&mut loan; let mut filled=fill_first.fill_to(256,u32::MAX,cancel);
    match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_before=&loan; let len_before=read_before.len(); assert_eq!(len_before,256);
    state.request_cancel();
    let fill_second=&mut loan; filled=fill_second.fill_to(target,u32::MAX,cancel);
    let read_after=&loan; let len_after=read_after.len(); assert_eq!(len_after,256);
    match filled {Err(error)=>Err(error),Ok(())=>panic!("初始化取消后不得进入乘法")}
}
