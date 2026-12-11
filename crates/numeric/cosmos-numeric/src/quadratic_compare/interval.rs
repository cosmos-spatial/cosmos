use crate::{IntegerSign, RadicalRef, RationalRef};
use core::cmp::Ordering::{self, Greater, Less};

/// @brief 只在整数闭包络严格分离时给出根式的精确次序。
/// @pre 输入分量已核准，分母及有根号时的根内数均为正。
/// @return 严格次序，或由完整根式比较裁决的 None。
/// @note 分量只尝试四个 u32 字。转型或计算越界与包络重叠均回退。
/// @complexity 固定次数机器整数运算，控制 O(1)，无新幅值区或共享状态。
pub(super) fn separated(left: RadicalRef<'_, '_, '_>, right: RadicalRef<'_, '_, '_>) -> Option<Ordering> {
    let [lmin, lmax] = enclose(left)?;
    let [rmin, rmax] = enclose(right)?;
    if lmax < rmin { Some(Less) }
    else if rmax < lmin { Some(Greater) }
    else { None }
}

fn enclose(value: RadicalRef<'_, '_, '_>) -> Option<[i128; 2]> {
    let center = value.center();
    let [n, d] = parts(center)?;
    let magnitude = i128::try_from(n / d).ok()?;
    // Rust 的截断除法在负非整数处需再减一，才能给出真正的下界。
    let lower_center = if matches!(center.numerator().sign(), IntegerSign::Negative) {
        (-magnitude).checked_sub(i128::from(n % d != 0))?
    } else {
        magnitude
    };
    let upper_center = lower_center.checked_add(1)?;
    let Some(radicand) = value.radicand() else {
        return Some([lower_center, upper_center]);
    };
    let [n, d] = parts(radicand)?;
    // 对所有整数 k，k² ≤ n/d 等价于 k² ≤ floor(n/d)。
    let lower_root = i128::try_from((n / d).isqrt()).ok()?;
    let upper_root = lower_root + 1;
    if matches!(value.sign(), IntegerSign::Negative) {
        Some([lower_center.checked_sub(upper_root)?, upper_center.checked_sub(lower_root)?])
    } else {
        Some([lower_center.checked_add(lower_root)?, upper_center.checked_add(upper_root)?])
    }
}

fn parts(value: &RationalRef<'_, '_>) -> Option<[u128; 2]> {
    Some([words(value.numerator().magnitude().limbs())?, words(value.denominator().limbs())?])
}

fn words(limbs: &[u32]) -> Option<u128> {
    if limbs.len() > 4 { return None; }
    Some(limbs.iter().rev().fold(0u128, |value, limb| (value << 32) | u128::from(*limb)))
}

/// 固定值对象的保守报价。先保留两个闭区间，再依次计算单端与一份分量。
pub(crate) const fn control_bytes() -> usize {
    core::mem::size_of::<(
        [RadicalRef<'_, '_, '_>; 3], [Option<[i128; 2]>; 2], [i128; 8],
        [Option<i128>; 2], [u128; 8], [Option<u128>; 2], Option<[u128; 2]>,
        [&RationalRef<'_, '_>; 3], [&[u32]; 2], [usize; 2], Option<Ordering>,
    )>()
}
