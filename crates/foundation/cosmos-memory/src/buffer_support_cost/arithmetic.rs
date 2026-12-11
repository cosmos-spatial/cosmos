//! 仅供本组件 const 描述组合；不建立运行期费用表。

/// 实取完整类型尺寸；超过 u64 表示时 None，O(1)，无分配或共享状态。
pub(super) const fn size<T>() -> Option<u64> {
    let value = core::mem::size_of::<T>();
    if usize::BITS > 64 && value > u64::MAX as usize { None } else { Some(value as u64) }
}

/// 逐项取 Option 后受检乘加，再受检加入全部成功子链的最大值。
/// 0×None 和非主导 None 均未知；无回绕、饱和或截断。
/// 时间 O(n+m)、空间 O(1)，n/m 为项数/子链数；仅 const 消费，无共享状态。
pub(super) const fn frame(terms: &[(u64, Option<u64>)], children: &[Option<u64>]) -> Option<u64> {
    let mut held = 0u64;
    let mut index = 0usize;
    while index < terms.len() {
        let value = match terms[index].1 { Some(value) => value, None => return None };
        let product = match terms[index].0.checked_mul(value) { Some(value) => value, None => return None };
        held = match held.checked_add(product) { Some(value) => value, None => return None };
        index += 1;
    }
    let mut peak = 0u64;
    index = 0;
    while index < children.len() {
        let value = match children[index] { Some(value) => value, None => return None };
        if value > peak { peak = value; }
        index += 1;
    }
    held.checked_add(peak)
}
