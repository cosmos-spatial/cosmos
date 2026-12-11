use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_foundation::checked::{checked_subrange, checked_u64_to_usize, checked_usize_to_u64};

fn invariant() -> Error { Error::new(ErrorCode::InternalInvariantViolation) }
fn capacity() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }

/// 在真实来源长度内先证明差与和，再受检转换；不形成任何新授权。
fn end(len: usize, offset: u64, count: u64) -> Result<u64> {
    let len = checked_usize_to_u64(len).ok_or_else(capacity)?;
    checked_subrange(len, offset, count).ok_or_else(invariant)
}

/// 借出已合法切片的只读子范围；末端空范围合法，非法范围返回IIV。
///
/// 返回寿命绑定实际来源；不证明domain归属，不复制/分配/析构元素。
/// 时间和额外空间O(1)，无回调或共享可变状态；表示转换失败为容量错误。
pub fn read_window<T>(source: &[T], offset: u64, count: u64) -> Result<&[T]> {
    let end = checked_u64_to_usize(end(source.len(), offset, count)?).ok_or_else(capacity)?;
    let offset = checked_u64_to_usize(offset).ok_or_else(capacity)?;
    source.get(offset..end).ok_or_else(invariant)
}

/// 独占借出真实子范围；失败保持全部值，末端空范围不解引用。
///
/// 活跃子借用阻止父片冲突访问。O(1)时间/额外空间，无申请、复制、回调；
/// 范围错误IIV、表示转换错误为容量错误，不签发领域归属或封存资格。
pub fn write_window<T>(source: &mut [T], offset: u64, count: u64) -> Result<&mut [T]> {
    let end = checked_u64_to_usize(end(source.len(), offset, count)?).ok_or_else(capacity)?;
    let offset = checked_u64_to_usize(offset).ok_or_else(capacity)?;
    source.get_mut(offset..end).ok_or_else(invariant)
}

/// 将真实独占切片分成无交叠两片；at可以等于长度，越界IIV且原值保持。
///
/// 返回寿命绑定来源，原生借用阻止父片冲突访问；O(1)时间/额外空间，
/// 无申请、复制、回调或析构，不授予任意旁列的domain关联证明。
pub fn split_window<T>(source: &mut [T], at: u64) -> Result<(&mut [T], &mut [T])> {
    end(source.len(), at, 0)?;
    let at = checked_u64_to_usize(at).ok_or_else(capacity)?;
    source.split_at_mut_checked(at).ok_or_else(invariant)
}
