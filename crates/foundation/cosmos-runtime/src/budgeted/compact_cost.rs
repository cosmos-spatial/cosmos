use core::alloc::{Layout, LayoutError};
use core::mem::size_of;
use core::num::TryFromIntError;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result, StorageExtent};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_usize_to_u64};
use cosmos_memory::{BufferElement, BufferLayout, Building, LoanBuffer};
use super::{BudgetedBuffer, two_buffer_control_cost};

fn capacity() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
fn size<T>() -> Result<u64> { checked_usize_to_u64(size_of::<T>()).ok_or_else(capacity) }
fn sum(terms: &[(u64,u64)]) -> Result<u64> {
    let mut total = 0;
    for &(count,value) in terms {
        total = checked_add(total, checked_mul(count,value).ok_or_else(capacity)?).ok_or_else(capacity)?;
    }
    Ok(total)
}

/// RBF03C具名压缩消费者的受检控制计划：更新后的E03B+Ccopy+CLayout。
///
/// 逐项对应任务包§4，真实布局包括固定ledger引用、完整错误/owner返回槽，
/// 以及内部Layout形成的每条具名子路径。全部size转换、和/常数乘积受检，
/// 错误为表示容量错误。O(1)时间/空间，无申请/回调，无共享可变状态。
///
/// 查询自身在调用前独立规划；实际编译器栈/spill和平台内部共享成本另核。
/// 原/新完整动态容量与借用输入还须另计；不是完整几何资源准入或最紧上界。
pub fn compact_control_cost<T: BufferElement>() -> Result<u64> {
    let copy = sum(&[
        (1,size::<core::result::Result<BudgetedBuffer<'_,T,Building>,(Error,BudgetedBuffer<'_,T,Building>)>>()?),
        (2,size::<BudgetedBuffer<'_,T,Building>>()?), (1,size::<LoanBuffer<'_,T>>()?),
        (1,size::<&[T]>()?), (1,size::<CancellationToken<'_>>()?), (2,size::<Result<()>>()?),
        (2,size::<Error>()?), (6,size::<usize>()?), (2,size::<u64>()?),
        (2,size::<Result<usize>>()?), (2,size::<Option<usize>>()?),
    ])?;
    let u = size::<u64>()?; let j = size::<usize>()?; let z = size::<Error>()?;
    let se = size::<StorageExtent>()?; let n = size::<Layout>()?; let x = size::<BufferLayout<T>>()?;
    let le = size::<LayoutError>()?;
    let rx = size::<Result<BufferLayout<T>>>()?; let rse = size::<Result<StorageExtent>>()?;
    let o64 = size::<Option<u64>>()?; let r64 = size::<Result<u64>>()?;
    let oj = size::<Option<usize>>()?; let rj = size::<Result<usize>>()?;
    let rn = size::<core::result::Result<Layout,LayoutError>>()?;
    let outer = sum(&[(3,u),(3,z),(1,se),(1,n),(1,x),(1,rx),(1,rse),(2,o64),(2,r64),(1,oj),(1,rj),(1,rn)])?;
    let extent = sum(&[(6,u),(1,j),(3,z),(1,se),(1,rse),(2,o64),(2,r64),(1,oj),(1,rj)])?;
    let align = sum(&[(4,u),(1,o64)])?;
    let multiply = sum(&[(2,u),(1,o64)])?;
    let to_usize = sum(&[(2,u),(2,size::<core::result::Result<usize,TryFromIntError>>()?),(2,oj)])?;
    let to_u64 = sum(&[(2,j),(2,size::<core::result::Result<u64,TryFromIntError>>()?),(2,o64)])?;
    let native = sum(&[(2,j),(1,n),(1,rn),(1,le)])?;
    sum(&[(1,two_buffer_control_cost::<T>()?),(1,copy),(1,outer),(1,extent),(1,align),(1,multiply),(1,to_usize),(1,to_u64),(1,native)])
}

#[cfg(test)]
#[path = "compact_cost_contract.rs"]
mod contract;
