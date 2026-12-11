use crate::{RadicalRef, RationalRef, single_radical::sign_order};
use core::cmp::Ordering::{self, Equal, Less};

/// @brief 在中心与带符号根项的次序无冲突时，确定两实根式之和的准确次序。
/// @pre 已核四个可能的有理输入分量及全部工作槽。根式的根内数严格为正。
/// @return 两项同向或至少一项相等时给出精确次序。相反或短交叉积无法判定时返回 None。
/// @note 平方根在正有理数上严格递增，负根反序。正根、无根、负根按符号比较，
/// 两个分项次序一致时，差值同号，可以相加而无需物化差值；相反时仍由定理 J 裁决。
/// @complexity O(1) 时间和控制空间，无分配。调用者在提前成功前观察取消。
pub(super) fn agreeing_order(
    left: RadicalRef<'_, '_, '_>,
    right: RadicalRef<'_, '_, '_>,
) -> Option<Ordering> {
    let center = rational_order(left.center(), right.center())?;
    let left_sign = sign_order(left.sign());
    let right_sign = sign_order(right.sign());
    let root = match (left.radicand(), right.radicand()) {
        (Some(b), Some(d)) if left_sign == right_sign => {
            let magnitude = rational_order(b, d)?;
            if left_sign == Less { magnitude.reverse() } else { magnitude }
        }
        _ => left_sign.cmp(&right_sign),
    };
    if center == Equal {
        Some(root)
    } else if root == Equal || center == root {
        Some(center)
    } else {
        None
    }
}

/// @brief 用正分母的交叉积比较规范有理数。
/// @pre 有理分量已通过外层 L 位核验。原减法的 2L+1 和 2L+2 许可包含于既有 M/W。
/// @return 每个分子幅值和分母至多两字时给出准确次序；其它输入沿原比较。
/// @complexity O(1)，无分配。两幅值都小于 2^64，交叉积严格小于 2^128。
fn rational_order(left: &RationalRef<'_, '_>, right: &RationalRef<'_, '_>) -> Option<Ordering> {
    let ln = left.numerator();
    let rn = right.numerator();
    let left_num = magnitude(ln.magnitude().limbs())?;
    let right_num = magnitude(rn.magnitude().limbs())?;
    let left_den = magnitude(left.denominator().limbs())?;
    let right_den = magnitude(right.denominator().limbs())?;
    let left_sign = sign_order(ln.sign());
    let right_sign = sign_order(rn.sign());
    let signs = left_sign.cmp(&right_sign);
    if signs != Equal {
        return Some(signs);
    }
    let cross = (u128::from(left_num) * u128::from(right_den))
        .cmp(&(u128::from(right_num) * u128::from(left_den)));
    Some(if left_sign == Less { cross.reverse() } else { cross })
}

fn magnitude(limbs: &[u32]) -> Option<u64> {
    match limbs {
        [] => Some(0),
        [lo] => Some(u64::from(*lo)),
        [lo, hi] => Some(u64::from(*lo) | (u64::from(*hi) << 32)),
        _ => None,
    }
}
