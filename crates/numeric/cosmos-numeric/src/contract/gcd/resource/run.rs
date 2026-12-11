//! G独立owner保活结果；scratch实际释放后再读取G和真实账目。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result,checked::checked_add};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerState};
use crate::{NaturalRef,NaturalCapacity,compare_natural};
use super::scratch::run_scratch;
/// 两布局同源、输入三个实际不交范围；G先申请初始化，再调用scratch作用域。
/// 成功只借G；Open/P0/U=E+D_G必须在scratch已归还时真实成立，随后仍读G。
/// 退出结束全部G借用、Loan、owner后实际释放退账；无清理分配或共享写。
/// 时间O(K³+target)、存储O(target)、额外控制O(1)，取消按原语/初始化长段观察。
pub(super) fn run_owned(ledger:&ResourceLedger,left:&NaturalRef<'_>,right:&NaturalRef<'_>,expected:&NaturalRef<'_>,g_capacity:&NaturalCapacity,scratch_capacity:&NaturalCapacity,g_layout:BufferLayout<u32>,scratch_layout:BufferLayout<u32>,cancel:CancellationToken<'_>)->Result<Ordering> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,g_layout); let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan(); let layout_ref=&g_layout; let target=layout_ref.capacity();
    let fill_loan=&mut loan; let filled=fill_loan.fill_to(target,u32::MAX,cancel); match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan; let filled_len=read_loan.len(); let inconsistent=filled_len!=target; if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan; let output=write_loan.as_mut_slice(); let work_g=&mut *output;
    let calculated=run_scratch(ledger,left,right,work_g,g_capacity,scratch_capacity,scratch_layout,cancel);
    let g_value=match calculated {Ok(g_value)=>g_value,Err(error)=>return Err(error)}; let g_ref=&g_value;
    let after_scratch=ledger.snapshot(); let g_bytes=g_layout.allocation_bytes(); let expected_used=checked_add(after_scratch.exit,g_bytes);
    let retained_used=match expected_used {Some(retained_used)=>retained_used,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let bad_used=after_scratch.used!=retained_used; let bad_pending=after_scratch.pending!=0; let bad_state=match after_scratch.state {LedgerState::Open=>false,LedgerState::Sealed|LedgerState::ClosedWithResult=>true};
    if bad_used||bad_pending||bad_state {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let compared=compare_natural(g_ref,expected,cancel); compared
}
