use crate::RationalCircleInput;
use core::num::NonZeroU64;

/// 规范根轴位界的纯算术摘要。求交方与独立 Checker 必须各自纳入真实原圆。
/// 分母为 1 时指数为 0，其余保守取二进制位长。
#[derive(Default)]
pub struct CircleAxisWidths {
    carrier: u64,
    center_numerator: u64,
    radius_numerator: u64,
    denominator_exponent: u64,
}

impl CircleAxisWidths {
    /// 纳入一个规范原圆，返回该圆全部有理分量的最大位长。O(1)，无动态分配。
    pub fn include(&mut self, circle: RationalCircleInput<'_, '_, '_>) -> u64 {
        let terms = [circle.h, circle.k, circle.radius_squared];
        let [x, y, radius] = terms.map(|term| term.numerator().magnitude().bit_len());
        let [dx, dy, dr] = terms.map(|term| term.denominator().bit_len());
        let denominator = dx.max(dy).max(dr);
        let carrier = x.max(y).max(radius).max(denominator);
        self.carrier = self.carrier.max(carrier);
        self.center_numerator = self.center_numerator.max(x).max(y);
        self.radius_numerator = self.radius_numerator.max(radius);
        let exponent = if denominator > 1 { denominator } else { 0 };
        self.denominator_exponent = self.denominator_exponent.max(exponent);
        carrier
    }

    /// 已纳入规范原圆时至少存在非零分母。此判断独立于可选位界是否溢出。
    pub fn has_circle(&self) -> bool {
        self.carrier != 0
    }

    /// @brief 覆盖同批异心圆规范根轴与首圆的分子、分母。
    /// @pre 已纳入本批所有原始圆。各圆以规范有理数表示，半径平方为正。
    /// @post 无圆或可选上界溢出返回 None，调用者使用原通用轴界。
    /// @complexity O(1) 时间与固定控制，无分配。
    pub fn bound(&self) -> Option<NonZeroU64> {
        if !self.has_circle() {
            return None;
        }
        let s = self.denominator_exponent;
        let u = self.center_numerator;
        let r = self.radius_numerator;
        // q=x²+y²−r² 的规范分子界为 Q，正分母至多 2^(5s)。
        let squares = u.checked_mul(2)?.checked_add(s.checked_mul(3)?)?.checked_add(1)?;
        let radius = r.checked_add(s.checked_mul(4)?)?;
        let q = squares.max(radius);
        // 圆心差乘二和两 q 之差分别定界。分母可等于 2 的幂，保留最高位。
        let center_difference = u.checked_add(s)?.checked_add(2)?;
        let center_denominator = s.checked_mul(2)?.checked_add(1)?;
        let constant_difference = q.checked_add(s.checked_mul(5)?)?.checked_add(1)?;
        let constant_denominator = s.checked_mul(10)?.checked_add(1)?;
        NonZeroU64::new(self.carrier.max(center_difference).max(center_denominator)
            .max(constant_difference).max(constant_denominator))
    }
}
