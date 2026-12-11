//! 两次真实初始化之间请求同state取消，完整owner结束后返回业务错误。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationState,CancellationToken,Result};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::NaturalCapacity;

/// 参数/跨调用保留量严格对应H_phase_fill；target>256由固定驱动保证。
/// 第一次真实fill_to256成功，第二次Cancelled且两次len均256。断言和
/// 请求在被测调用段外；无回调或生产栈内注入。Err不进入算术，owner
/// 真实归还后退账；O(target)已申请空间，控制O(1)，清理不分配/取消。
pub(super) fn run_fill(ledger:&ResourceLedger,capacity:&NaturalCapacity,layout:BufferLayout<u32>,state:&CancellationState,cancel:CancellationToken<'_>)->Result<Ordering> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout);
    let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner;
    let mut loan=owner_ref.loan();
    let target=capacity.limb_capacity();
    assert!(target>256);
    let mut filled={let fill_loan=&mut loan;fill_loan.fill_to(256,0,cancel)};
    match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let len_before={let read_loan=&loan;read_loan.len()};
    assert_eq!(len_before,256);
    state.request_cancel();
    filled={let fill_loan=&mut loan;fill_loan.fill_to(target,0,cancel)};
    let len_after={let read_loan=&loan;read_loan.len()};
    assert_eq!(len_before,256);assert_eq!(len_after,256);
    match filled {Err(error)=>Err(error),Ok(())=>panic!("初始化取消后不得进入左移")}
}
