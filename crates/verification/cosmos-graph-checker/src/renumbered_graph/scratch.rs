use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::{Building,bitmap_storage_bytes};
use cosmos_runtime::BudgetedBuffer;
use super::checked::{observe,to_usize};
/// 五真实Loan容量全部预检；不truncate/写入，失败保持原前缀和owner责任。
/// 空域也先取消；容量错误为表示容量错，O(1)，无申请、共享写或延长借用。
pub(super) fn preflight_scratch(shape:(u64,u64,u64,u64,u64),qv:&mut BudgetedBuffer<'_,u64,Building>,qe:&mut BudgetedBuffer<'_,u64,Building>,
    bitmap:&mut BudgetedBuffer<'_,u8,Building>,vertex_lane:&mut BudgetedBuffer<'_,u8,Building>,edge_lane:&mut BudgetedBuffer<'_,u8,Building>,cancel:CancellationToken<'_>)->Result<()>{
    let operation=observe(cancel);operation?;let(n64,m64,r,lv,le)=shape;let _=(r,lv,le);
    let mut converted=to_usize(n64);let n=converted?;converted=to_usize(m64);let m=converted?;
    let bits=core::cmp::max(n64,m64);let bitmap_result=bitmap_storage_bytes(bits);let bitmap_need=bitmap_result?;
    let qv_loan=qv.loan();let qe_loan=qe.loan();let bitmap_loan=bitmap.loan();let vertex_loan=vertex_lane.loan();let edge_loan=edge_lane.loan();
    let mut capacity=qv_loan.capacity();let mut invalid=capacity<n;
    if invalid{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);return Err(error);}
    capacity=qe_loan.capacity();invalid=capacity<m;if invalid{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);return Err(error);}
    capacity=bitmap_loan.capacity();invalid=capacity<bitmap_need;if invalid{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);return Err(error);}
    capacity=vertex_loan.capacity();invalid=capacity<n;if invalid{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);return Err(error);}
    capacity=edge_loan.capacity();invalid=capacity<m;if invalid{let error=Error::new(ErrorCode::RepresentationCapacityExceeded);return Err(error);}
    Ok(())
}
