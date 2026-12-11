//! S/R同真实owner，C先释放后读取账目和仍存活的两个输出。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result,checked::checked_add};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerState};
use crate::{NaturalRef,NaturalCapacity,compare_natural};
use super::{scratch::calculate_with_scratch,split::split_sqrt_outputs};
/// 两受检布局完整计D；输出先申请初始化分区，再申请C，此时只有输出Loan。
/// C真实归还后核Open/P0/U=E+Dout，之后实际消费S/R；结果不能逃逸owner。
/// 最后两视图、输出Loan和owner顺序结束，归还后退账；无清理分配或共享写。
/// N位O(N²)位工作、O(N)位存储及O(1)额外控制，取消按初始化及算术有界段观察。
pub(super) fn run_owned(ledger:&ResourceLedger,n:&NaturalRef<'_>,expected_s:&NaturalRef<'_>,expected_r:&NaturalRef<'_>,s_capacity:&NaturalCapacity,r_capacity:&NaturalCapacity,c_capacity:&NaturalCapacity,output_layout:BufferLayout<u32>,scratch_layout:BufferLayout<u32>,cancel:CancellationToken<'_>)->Result<Ordering> {
    let allocated=BudgetedBuffer::<u32,Building>::try_allocate(ledger,output_layout); let mut owner=match allocated {Ok(owner)=>owner,Err(error)=>return Err(error)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan(); let layout_ref=&output_layout; let target=layout_ref.capacity();
    let fill_loan=&mut loan; let filled=fill_loan.fill_to(target,u32::MAX,cancel); match filled {Ok(())=>(),Err(error)=>return Err(error)}
    let read_loan=&loan; let filled_len=read_loan.len(); let inconsistent=filled_len!=target; if inconsistent {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let write_loan=&mut loan; let output=write_loan.as_mut_slice(); let partition_output=&mut *output; let partitioned=split_sqrt_outputs(partition_output,s_capacity,r_capacity);
    let parts=match partitioned {Ok(parts)=>parts,Err(error)=>return Err(error)}; let (root_output,remainder_output)=parts;
    let work_root=&mut *root_output; let work_remainder=&mut *remainder_output;
    let calculated=calculate_with_scratch(ledger,n,work_root,work_remainder,s_capacity,r_capacity,c_capacity,scratch_layout,cancel); let values=match calculated {Ok(values)=>values,Err(error)=>return Err(error)};
    let (s_value,r_value)=values; let s_ref=&s_value; let r_ref=&r_value;
    let after_scratch=ledger.snapshot(); let output_bytes=output_layout.allocation_bytes(); let sum=checked_add(after_scratch.exit,output_bytes); let expected_used=match sum {Some(expected_used)=>expected_used,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let open=match after_scratch.state {LedgerState::Open=>true,LedgerState::Sealed|LedgerState::ClosedWithResult=>false};
    let bad_snapshot=!open||after_scratch.pending!=0||after_scratch.used!=expected_used; if bad_snapshot {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let s_compared=compare_natural(s_ref,expected_s,cancel); let s_order=match s_compared {Ok(s_order)=>s_order,Err(error)=>return Err(error)};
    let selected=match s_order {Ordering::Less=>Ordering::Less,Ordering::Greater=>Ordering::Greater,Ordering::Equal=>{let r_compared=compare_natural(r_ref,expected_r,cancel); let r_order=match r_compared {Ok(r_order)=>r_order,Err(error)=>return Err(error)}; r_order}}; Ok(selected)
}
