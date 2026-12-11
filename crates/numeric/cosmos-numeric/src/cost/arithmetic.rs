//! const 描述组合；不把报价函数求值帧当成运行期业务成本。

/// 实际完整类型尺寸受检转为 u64，不假定所有目标都是 64 位。
/// O(1) 时间/空间，无申请或共享状态，仅供 const 消费。
pub(crate) const fn size<T>() -> Option<u64> {
    let value = core::mem::size_of::<T>();
    if usize::BITS > 64 && value > u64::MAX as usize { None } else { Some(value as u64) }
}

/// 父槽受检求和后加串行子链严格最大值；None、乘加溢出均传播。
/// 先解 Option 再乘，0×None 仍未知；非主导 None 不被忽略。
/// O(n+m) 时间/O(1) 空间，n/m 为项数/子链数；不申请或建立实际权限。
pub(crate) const fn frame(terms: &[(u64, Option<u64>)], children: &[Option<u64>]) -> Option<u64> {
    let mut held = 0_u64;
    let mut index = 0_usize;
    while index < terms.len() {
        let value = match terms[index].1 { Some(value) => value, None => return None };
        let product = match terms[index].0.checked_mul(value) { Some(value) => value, None => return None };
        held = match held.checked_add(product) { Some(value) => value, None => return None };
        index += 1;
    }
    let mut peak = 0_u64;
    index = 0;
    while index < children.len() {
        let value = match children[index] { Some(value) => value, None => return None };
        if value > peak { peak = value; }
        index += 1;
    }
    held.checked_add(peak)
}
