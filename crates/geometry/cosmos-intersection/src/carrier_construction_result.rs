use crate::{ExactCircle, ExactLine};
use cosmos_numeric::RationalRef;

/// 两点的有理直线准入结果。
pub enum TwoPointLine<'o> {
    /// 输入点精确重合。
    RepeatedPoint,
    /// 可重借的唯一有理直线。
    InDomain(ExactLine<'o>),
    /// 非有理点的唯一共轭直线无法包含另一点。
    OutsideDomain { conjugate_line: ExactLine<'o> },
}

/// 指定有理圆心与点的圆载体准入结果。
pub enum CenterPointCircle<'o> {
    /// 点等于圆心，半径为零。
    ZeroRadius,
    /// 唯一正半径有理圆。
    InDomain(ExactCircle<'o>),
    /// 平方距离根项系数严格非零，可据原始输入回核。
    OutsideDomain {
        radical_coefficient: RationalRef<'o, 'o>,
    },
}

/// 三点的有理圆载体准入结果。
pub enum ThreePointCircle<'o> {
    /// 至少两点精确重合。
    RepeatedPoint,
    /// 唯一正半径有理圆。
    InDomain(ExactCircle<'o>),
    /// 完整有理系统不相容，且三点共线。
    Collinear(CircleContradiction<'o>),
    /// 完整有理系统不相容，且三点决定唯一的非有理实圆。
    OutsideDomain(CircleContradiction<'o>),
}

/// 定序的有理矛盾行组合。每点按常数行、根项行排列，纯有理点的根项权重为零。
/// 仅为局部数值证据。使用者依原输入重验约束与退化条件。
pub struct CircleContradiction<'o> {
    pub(crate) weights: [RationalRef<'o, 'o>; 6],
}

impl<'o> CircleContradiction<'o> {
    /// 借出按原三点次序排列的组合系数。
    pub fn weights(&self) -> [&RationalRef<'o, 'o>; 6] {
        self.weights.each_ref()
    }
}
