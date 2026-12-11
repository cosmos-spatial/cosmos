//! 仅const求完整尺寸与线性父和，任一未知包括0倍未知均严格传播。

pub(super) const fn size<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}

/// 每项先取完整已知值，再受检乘加；O(N)时间/O(1)空间，仅const消费者。
pub(super) const fn sum(terms: &[(u64, Option<u64>)]) -> Option<u64> {
    let mut index = 0;
    let mut total = 0_u64;
    while index < terms.len() {
        let value = match terms[index].1 { Some(value) => value, None => return None };
        let term = match value.checked_mul(terms[index].0) { Some(value) => value, None => return None };
        total = match total.checked_add(term) { Some(value) => value, None => return None };
        index += 1;
    }
    Some(total)
}
