use super::fraction::Fraction;
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::IntegerSign;

/// 两个严格正的规范系数，分别用于长度和平方长度。
#[derive(Clone, Copy)]
pub(in crate::publication::similarity) struct Scale {
    pub(super) linear: Fraction,
    pub(super) squared: Fraction,
}

impl Scale {
    /// @brief 核对全部参数后选取纯缩放。倍率或平方倍率超出窄幅域时沿用一般路径。
    /// @return Some 仅表示四个参数均规范，矩阵为 sI 且 s>0，平移为零。
    /// None 时调用方通过一般路径执行原有参数校验与计算。
    pub(in crate::publication::similarity) fn from_parameters(
        [a, b, tx, ty]: [RationalInputLimbs<'_>; 4],
    ) -> Option<Self> {
        if !matches!(a.sign, IntegerSign::Positive)
            || [b, tx, ty].iter().any(|v| !matches!(v.sign, IntegerSign::Zero)
                || !v.numerator.is_empty() || v.denominator != [1])
        {
            return None;
        }
        let linear = Fraction::decode(a).ok().flatten()?;
        if !linear.reduced() { return None; }
        let squared = linear.multiply(linear)?;
        Some(Self { linear, squared })
    }
}
