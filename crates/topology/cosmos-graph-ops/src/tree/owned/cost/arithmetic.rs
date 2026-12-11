//! const 受检尺寸、完整项和与严格峰值；不建立运行期费用表。
pub(super) const fn size<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}
/// 任一未知（包括0倍未知）和每次乘加溢出都拒绝；O(N)/O(1)，仅const。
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
/// 完整消费每个必需项，非主导None也拒绝；O(N)/O(1)，仅const。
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
