use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_add, checked_mul, checked_usize_to_u64};
use cosmos_memory::{Bitmap, BufferLayout, Dirty, Lifo, LoanBuffer, MarkOutcome, Ready};
use crate::{Domain, DomainMarks, DomainRange, Frontier, Position};

fn capacity() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
fn size<T>() -> Result<u64> { checked_usize_to_u64(size_of::<T>()).ok_or_else(capacity) }
fn sum(terms: &[(u64, u64)]) -> Result<u64> {
    let mut total = 0;
    for &(count, value) in terms {
        total = checked_add(total, checked_mul(count, value).ok_or_else(capacity)?).ok_or_else(capacity)?;
    }
    Ok(total)
}

/// RBF04具名四owner组合的局部控制覆盖C04，逐项对应任务包§6实际布局。
///
/// 两种P/Q用途各用独立DomainMarks布局；完整Dirty/Ready返回、loan与原生
/// slice胖指针均具名计入。全部size转换、和与常数乘积受检，错误为表示
/// 容量错误。O(1)时间/空间，无申请/回调；K/P/Q不需要可复制。
///
/// 此查询与四Layout形成属于独立规划路径，其自身峰值须由后继另行组合。
/// 返回值用于固定调用深度，不能用于递归叠加；不含编译器完整栈/spill或
/// 平台内部共享成本，不签发完整资源准入。E04还须受检加入两份E03B。
pub fn traversal_control_cost<K, P, Q>() -> Result<u64> {
    let d = size::<Domain<K>>()?;
    let b = size::<Bitmap<'_, Dirty>>()?.max(size::<Bitmap<'_, Ready>>()?);
    let m = size::<DomainMarks<'_, '_, K, P, Dirty>>()?
        .max(size::<DomainMarks<'_, '_, K, P, Ready>>()?)
        .max(size::<DomainMarks<'_, '_, K, Q, Dirty>>()?)
        .max(size::<DomainMarks<'_, '_, K, Q, Ready>>()?);
    let f = size::<Frontier<'_, '_, K, P>>()?;
    let h = size::<Lifo<'_>>()?;
    let l8 = size::<LoanBuffer<'_, u8>>()?;
    let l64 = size::<LoanBuffer<'_, u64>>()?;
    let x = size::<BufferLayout<u8>>()?.max(size::<BufferLayout<u64>>()?);
    let v = size::<Position<'_, K>>()?.max(size::<DomainRange<'_, K>>()?).max(size::<Option<Position<'_, K>>>()?);
    let z = size::<Error>()?;
    let t = size::<CancellationToken<'_>>()?;
    let bp = size::<core::result::Result<Bitmap<'_, Dirty>, (Error, LoanBuffer<'_, u8>)>>()?;
    let br = size::<core::result::Result<Bitmap<'_, Ready>, (Error, Bitmap<'_, Dirty>)>>()?;
    let bs = size::<core::result::Result<Bitmap<'_, Dirty>, (Error, Bitmap<'_, Dirty>)>>()?
        .max(size::<core::result::Result<Bitmap<'_, Dirty>, (Error, Bitmap<'_, Ready>)>>()?);
    let mp = size::<core::result::Result<DomainMarks<'_, '_, K, P, Dirty>, (Error, LoanBuffer<'_, u8>)>>()?
        .max(size::<core::result::Result<DomainMarks<'_, '_, K, Q, Dirty>, (Error, LoanBuffer<'_, u8>)>>()?);
    let mr = size::<core::result::Result<DomainMarks<'_, '_, K, P, Ready>, (Error, DomainMarks<'_, '_, K, P, Dirty>)>>()?
        .max(size::<core::result::Result<DomainMarks<'_, '_, K, Q, Ready>, (Error, DomainMarks<'_, '_, K, Q, Dirty>)>>()?);
    let hp = size::<core::result::Result<Lifo<'_>, (Error, LoanBuffer<'_, u64>)>>()?;
    let fp = size::<core::result::Result<Frontier<'_, '_, K, P>, (Error, LoanBuffer<'_, u64>)>>()?;
    let ru = size::<Result<()>>()?;
    let rb = size::<Result<bool>>()?;
    let rm = size::<Result<MarkOutcome>>()?;
    let rn = size::<Result<Option<u64>>>()?;
    let rp = size::<Result<Option<Position<'_, K>>>>()?;
    let a = sum(&[
        (8, size::<u64>()?), (8, size::<usize>()?), (2, size::<u8>()?), (2, size::<bool>()?),
        (2, size::<Option<u64>>()?), (2, size::<Option<usize>>()?),
        (2, size::<Result<u64>>()?), (2, size::<Result<usize>>()?), (2, z), (1, t),
    ])?;
    let entry = sum(&[(2,d), (2,m), (1,f), (2,l8), (1,l64), (4,x), (8,v), (1,t), (2,z), (1,a)])?;
    let prepare = sum(&[(2,m), (2,b), (1,bp), (1,mp), (2,h), (1,hp), (2,f), (1,fp), (2,l8), (2,l64), (1,a)])?;
    let reset = sum(&[(2,m), (2,b), (1,br), (1,bs), (1,mr), (2,l8), (2,ru), (1,a)])?;
    let scan = sum(&[(1,m), (1,b), (2,rb), (2,rm), (2,ru), (1,a)])?;
    let frontier = sum(&[(2,f), (2,h), (1,rn), (1,rp), (2,ru), (2,v), (1,l64), (1,a)])?;
    let window = sum(&[
        (2,d), (8,v), (1,size::<Result<(DomainRange<'_, K>, DomainRange<'_, K>)>>()?),
        (1,size::<Result<Position<'_, K>>>()?), (1,size::<Result<DomainRange<'_, K>>>()?),
        (1,size::<Result<(&mut [u64], &mut [u64])>>()?), (2,size::<Result<&mut [u64]>>()?),
        (2,size::<Result<&[u64]>>()?), (1,a),
    ])?;
    checked_add(entry, prepare.max(reset).max(scan).max(frontier).max(window)).ok_or_else(capacity)
}

#[cfg(test)]
mod contract {
    #[test]
    fn checked_cost_arithmetic_rejects_overflow() {
        assert_eq!(super::sum(&[(2, u64::MAX)]).unwrap_err().code, cosmos_foundation::ErrorCode::RepresentationCapacityExceeded);
        assert_eq!(super::sum(&[(1, u64::MAX), (1, 1)]).unwrap_err().code, cosmos_foundation::ErrorCode::RepresentationCapacityExceeded);
    }
}
