//! 仅供 const 组合的严格受检尺寸、乘加与子链峰值。

pub(crate) const fn size<T>() -> Option<u64> {
    let value = core::mem::size_of::<T>();
    if usize::BITS > 64 && value > u64::MAX as usize { None } else { Some(value as u64) }
}

/// 父项逐个受检后加最深子链；非主导 None、0×None、乘加溢出均失败。
/// 时间 O(n+m)，n/m 为项/子链数，额外空间 O(1)，只在 const 中消费。
pub(crate) const fn frame(terms: &[(u64, Option<u64>)], children: &[Option<u64>]) -> Option<u64> {
    let mut held = 0u64;
    let mut i = 0;
    while i < terms.len() {
        let value = match terms[i].1 { Some(value) => value, None => return None };
        let product = match terms[i].0.checked_mul(value) { Some(value) => value, None => return None };
        held = match held.checked_add(product) { Some(value) => value, None => return None };
        i += 1;
    }
    let mut peak = 0;
    i = 0;
    while i < children.len() {
        let value = match children[i] { Some(value) => value, None => return None };
        if value > peak { peak = value; }
        i += 1;
    }
    held.checked_add(peak)
}
