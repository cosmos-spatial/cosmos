use core::alloc::Layout;
use core::mem::size_of;
use core::num::TryFromIntError;
use core::ptr::NonNull;
use core::sync::atomic::{AtomicUsize,Ordering};
use cosmos_foundation::{Error,ErrorCode,Result};
use cosmos_foundation::checked::{checked_add,checked_mul,checked_usize_to_u64};
use cosmos_memory::{BufferElement,Frozen,OwnedBuffer,PreparedControl,SharedBuffer,SharedControlLayout,UniqueShared,shared_attach_control_cost,shared_query_control_cost};
use crate::{ResourceLedger,LedgerSnapshot,LiveCharge,PendingCharge,ledger::ResultChargePair};
use super::{BudgetedBuffer,PendingGuard,ReleaseAfterOwner,two_buffer_control_cost};
use super::shared::{PreparedResult,ReleasePrepared};

fn capacity() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
fn size<T>() -> Result<u64> { checked_usize_to_u64(size_of::<T>()).ok_or_else(capacity) }
fn sum(terms: &[(u64,u64)]) -> Result<u64> {
    let mut total = 0;
    for &(count,value) in terms {
        total = checked_add(total,checked_mul(count,value).ok_or_else(capacity)?).ok_or_else(capacity)?;
    }
    Ok(total)
}

/// RBF03D具名共享消费者的固定计划：实取E03B及prepare/finish/share/query。
///
/// 包含完整attach临时值、显式close来源/算术及CAS步进与只读查询引用链。
/// 所有size转u64、和、常数乘积受检；错误为表示容量错误。O(1)，无申请
/// 或回调；规划自身在调用前另核，实际栈帧/spill及平台共享成本另登记。
/// 动态载荷加完整控制块另外计费，不签发结构/几何或完整资源准入。
pub fn shared_result_control_cost<T: BufferElement>() -> Result<u64> {
    let prepare = sum(&[
        (2,size::<BudgetedBuffer<'_,T,Frozen>>()?), (2,size::<PreparedResult<'_,T>>()?),
        (2,size::<ReleasePrepared<'_>>()?), (3,size::<PreparedControl<T>>()?),
        (2,size::<UniqueShared<T>>()?), (3,size::<SharedControlLayout<T>>()?),
        (1,size::<Result<SharedControlLayout<T>>>()?), (1,size::<Result<PreparedControl<T>>>()?),
        (1,size::<Result<PendingCharge<'_>>>()?),
        (1,size::<core::result::Result<PreparedResult<'_,T>,(Error,BudgetedBuffer<'_,T,Frozen>)>>()?),
        (2,size::<PendingGuard<'_>>()?), (2,size::<ReleaseAfterOwner<'_>>()?),
        (2,size::<OwnedBuffer<T,Frozen>>()?), (3,size::<Error>()?),
        (4,size::<u64>()?), (3,size::<usize>()?), (2,size::<Layout>()?),
        (1,size::<core::result::Result<u64,TryFromIntError>>()?), (1,size::<Option<u64>>()?),
        (1,size::<Result<u64>>()?), (1,shared_attach_control_cost::<T>()?),
    ])?;
    let finish = sum(&[
        (2,size::<PreparedResult<'_,T>>()?), (2,size::<ReleasePrepared<'_>>()?),
        (1,size::<core::result::Result<SharedBuffer<T>,(Error,PreparedResult<'_,T>)>>()?),
        (4,size::<Option<LiveCharge<'_>>>()?), (2,size::<LiveCharge<'_>>()?),
        (2,size::<ResourceLedger>()?), (1,size::<LedgerSnapshot>()?), (3,size::<Error>()?),
        (6,size::<u64>()?), (2,size::<&ResourceLedger>()?),
        (4,size::<&mut Option<LiveCharge<'_>>>()?), (2,size::<Result<()>>()?),
        (2,size::<Option<u64>>()?), (2,size::<Result<u64>>()?),
        (2,size::<Option<&LiveCharge<'_>>>()?), (4,size::<&LiveCharge<'_>>()?),
        (2,size::<&Option<LiveCharge<'_>>>()?), (2,size::<bool>()?),
    ])?;
    let share = sum(&[
        (3,size::<SharedBuffer<T>>()?), (1,size::<Result<SharedBuffer<T>>>()?),
        (2,size::<UniqueShared<T>>()?), (2,size::<SharedControlLayout<T>>()?),
        (2,size::<Layout>()?), (2,size::<NonNull<()>>()?), (6,size::<usize>()?),
        (2,size::<core::result::Result<usize,usize>>()?), (2,size::<Error>()?),
        (2,size::<bool>()?), (2,size::<Result<bool>>()?), (2,size::<Ordering>()?),
        (2,size::<&AtomicUsize>()?), (2,size::<&mut usize>()?),
    ])?;
    sum(&[
        (1,two_buffer_control_cost::<T>()?), (1,prepare), (1,finish), (1,share),
        (1,shared_query_control_cost::<T>()?), (2,size::<&PreparedResult<'_,T>>()?),
    ])
}

/// 四份已检结果共同移交的附加固定控制。载荷和实际共享块分别计量。
pub fn four_shared_results_control_cost<T: BufferElement>() -> Result<u64> {
    batch_control_cost::<T, 4>()
}

/// 三份冻结结果同账提交的附加固定控制。调用方另计公共共享准备控制、
/// 每份冻结载荷和实际共享控制块，并计入业务层结果移交槽。
pub fn three_shared_results_control_cost<T: BufferElement>() -> Result<u64> {
    batch_control_cost::<T, 3>()
}

/// 两份冻结结果同账提交的附加固定控制，载荷及实际共享块另外计量。
pub fn two_shared_results_control_cost<T: BufferElement>() -> Result<u64> {
    batch_control_cost::<T, 2>()
}

fn batch_control_cost<T: BufferElement, const N: usize>() -> Result<u64> {
    type Finish<'a, T, const N: usize> = core::result::Result<[SharedBuffer<T>; N], (Error, [PreparedResult<'a, T>; N])>;
    sum(&[
        (2, size::<[PreparedResult<'_, T>; N]>()?),
        (2, size::<Finish<'_, T, N>>()?),
        (2, size::<[&mut PreparedResult<'_, T>; N]>()?),
        (4, size::<[ResultChargePair<'_, '_>; N]>()?),
        (2, size::<[SharedBuffer<T>; N]>()?),
        (2, size::<core::slice::Iter<'_, PreparedResult<'_, T>>>()?),
        (2, size::<ResourceLedger>()?), (1, size::<LedgerSnapshot>()?),
        (2, size::<&ResourceLedger>()?), (4, size::<Error>()?),
        (4, size::<Option<LiveCharge<'_>>>()?), (4, size::<Option<&LiveCharge<'_>>>()?),
        (4, size::<Result<u64>>()?), (4, size::<Option<u64>>()?),
        (6, size::<u64>()?), (2, size::<Result<()>>()?),
    ])
}

#[cfg(test)]
#[path = "shared_cost_contract.rs"]
mod contract;
