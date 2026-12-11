//! 仅供本具名const公式使用的精确受检算术，不建立运行期费用表。

/// 实取完整类型尺寸；超出u64表示时未知，O(1)，无分配或共享状态。
pub(super) const fn size<T>() -> Option<u64> {
    let value = core::mem::size_of::<T>();
    if usize::BITS > 64 && value > u64::MAX as usize { None } else { Some(value as u64) }
}

/// 按完整项表受检求和；先取Option再乘，故零乘未知仍为None。
/// 时间O(n)、辅助空间O(1)，n为项数；精确u64，不回绕、饱和或分配。
const fn sum(terms: &[(u64, Option<u64>)]) -> Option<u64> {
    let mut total = 0_u64;
    let mut index = 0_usize;
    while index < terms.len() {
        let value = match terms[index].1 { Some(value) => value, None => return None };
        let product = match terms[index].0.checked_mul(value) { Some(value) => value, None => return None };
        total = match total.checked_add(product) { Some(value) => value, None => return None };
        index += 1;
    }
    Some(total)
}

/// 每项先取成功值才参与比较；任一非主导None仍未知，空子链表的已知max为0。
/// 时间O(n)、辅助空间O(1)，n为子链数；不分配或改变共享状态。
const fn maximum(children: &[Option<u64>]) -> Option<u64> {
    let mut peak = 0_u64;
    let mut index = 0_usize;
    while index < children.len() {
        let value = match children[index] { Some(value) => value, None => return None };
        if value > peak { peak = value; }
        index += 1;
    }
    Some(peak)
}

/// 同一生产聚合器组合父帧全部项和最深完整子链；任一失败返回None。
/// 时间O(n+m)、辅助空间O(1)，n/m为项/子链数；仅供const规划，不计为被报价运行帧。
pub(super) const fn frame(terms: &[(u64, Option<u64>)], children: &[Option<u64>]) -> Option<u64> {
    let held = match sum(terms) { Some(value) => value, None => return None };
    let child = match maximum(children) { Some(value) => value, None => return None };
    held.checked_add(child)
}
