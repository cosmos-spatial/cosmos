//! 只在 const 消费的尺寸及受检组合；不产生运行期辅助帧。

pub(super) const fn size<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}
/// 固定 N 项 O(N)/O(1)，包括 0×None 均传播未知，不回绕或饱和。
pub(super) const fn sum(terms: &[(u64, Option<u64>)]) -> Option<u64> {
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
/// 固定 N 项串行峰值 O(N)/O(1)，非主导项未知也拒绝。
pub(super) const fn maximum(terms: &[Option<u64>]) -> Option<u64> {
    let mut index = 0;
    let mut peak = 0;
    while index < terms.len() {
        let value = match terms[index] { Some(value) => value, None => return None };
        if value > peak { peak = value; }
        index += 1;
    }
    Some(peak)
}
