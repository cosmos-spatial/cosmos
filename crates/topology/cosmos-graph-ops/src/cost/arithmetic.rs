//! 只在 const 求值的真实父项受检线性组合。
pub(super) const fn size<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}
/// 固定 N 项 O(N)/O(1)，未知先传播，包括零倍未知；乘加溢出拒绝。
pub(super) const fn sum(terms: &[(u64,Option<u64>)]) -> Option<u64> {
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
