//! 仅供 const 报价使用的受检组合；未知包括零倍未知均不消失。

pub(super) const fn size<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}

/// O(N)/O(1) 线性组合；先取得每项已知值，再受检乘加，不饱和或回绕。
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

/// O(N)/O(1) 串行子链峰值；非主导项未知也拒绝整个报价。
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
