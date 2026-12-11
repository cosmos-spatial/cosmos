use core::cmp::Ordering;

const FRACTION_BITS: u32 = 20;
const SCALE: i128 = 1 << FRACTION_BITS;

/// @brief 用整根余量建立线性根式的严格可证闭区间。
/// @post 返回符号仅当整个区间确定该符号。乘加超限或区间含零时交回精确核。
/// @complexity 根项数 N，O(N) 固定宽算术，O(1) 存储，无分配。
pub(super) fn sign(constant: i128, terms: &[(i128, u64)]) -> Option<Ordering> {
    let base = constant.checked_mul(SCALE)?;
    let (lo, hi) = terms.iter().try_fold((base, base), |(lo, hi), &(weight, root)| {
        if weight == 0 { return Some((lo, hi)); }
        // root≤u64::MAX，左移 40 位后仍在 u128 内。整数平方根给出真值两侧。
        let scaled = u128::from(root) << (2 * FRACTION_BITS);
        let floor = scaled.isqrt();
        let ceil = floor + u128::from(floor * floor != scaled);
        let [lo_root, hi_root] = if weight > 0 { [floor, ceil] } else { [ceil, floor] };
        let lo = lo.checked_add(weight.checked_mul(lo_root as i128)?)?;
        let hi = hi.checked_add(weight.checked_mul(hi_root as i128)?)?;
        Some((lo, hi))
    })?;
    if lo == hi || lo > 0 { Some(lo.cmp(&0)) }
    else if hi < 0 { Some(Ordering::Less) }
    else { None }
}
