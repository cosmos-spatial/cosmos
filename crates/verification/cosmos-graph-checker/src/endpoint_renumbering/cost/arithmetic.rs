//! 仅const使用的完整尺寸及受检聚合，不建立运行期费用项表。
pub(crate) const fn size<T>() -> Option<u64> {
    let value = core::mem::size_of::<T>();
    if usize::BITS > 64 && value > u64::MAX as usize { None } else { Some(value as u64) }
}
/// N项时间O(N)、控制O(1)；0×None仍None，乘加均拒绝溢出。
pub(crate) const fn sum(terms: &[(u64,Option<u64>)]) -> Option<u64> {
    let mut total = 0u64;
    let mut index = 0;
    while index < terms.len() {
        let value = match terms[index].1 { Some(value) => value, None => return None };
        let term = match value.checked_mul(terms[index].0) { Some(term) => term, None => return None };
        total = match total.checked_add(term) { Some(total) => total, None => return None };
        index += 1;
    }
    Some(total)
}
/// 所有N项逐项核未知，非主导None也拒绝；O(N)时间/O(1)控制。
pub(crate) const fn maximum(terms: &[Option<u64>]) -> Option<u64> {
    let mut peak = 0;
    let mut index = 0;
    while index < terms.len() {
        let value = match terms[index] { Some(value) => value, None => return None };
        if value > peak { peak = value; }
        index += 1;
    }
    Some(peak)
}
