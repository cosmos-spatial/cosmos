//! 仅const消费尺寸和项表；未知包含0×None均拒绝，乘加不截断。
pub(in crate::tree) const fn size<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}
/// N项时间O(N)、辅助空间O(1)；只在const/inline const调用。
pub(in crate::tree) const fn sum(terms: &[(u64, Option<u64>)]) -> Option<u64> {
    let mut index = 0;
    let mut total = 0u64;
    while index < terms.len() {
        let value = match terms[index].1 { Some(value) => value, None => return None };
        let term = match value.checked_mul(terms[index].0) { Some(value) => value, None => return None };
        total = match total.checked_add(term) { Some(value) => value, None => return None };
        index += 1;
    }
    Some(total)
}

/// 全部必需项先传播未知，再取串行峰值；N项O(N)/O(1)，仅const消费。
pub(super) const fn maximum(terms: &[Option<u64>]) -> Option<u64> {
    let mut at = 0;
    let mut peak = 0;
    while at < terms.len() {
        let value = match terms[at] { Some(value) => value, None => return None };
        if value > peak { peak = value; }
        at += 1;
    }
    Some(peak)
}
