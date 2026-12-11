//! 为首次偏置排列构造保留共同实分支的代数载体交点。

mod cartesian;
mod compare;
mod outcome;

pub use compare::{algebraic_coordinate_cmp, algebraic_point_cmp};
pub use outcome::{AlgebraicCarrier, AlgebraicCoordinateFormula, AlgebraicPair, AlgebraicPointFormula};

use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_numeric::RadicalWorkspace;
use core::cmp::Ordering;

/// @brief 在当前两载体公共根基上求完整实交。此入口处理载体，有限片段由调用者筛选。
/// @pre 载体系数行均属于当前工作区。每条载体仅引入至多一个源根；直线非退化，圆半径平方正。
/// @post 两点的两轴各用同一判别式与同号外根。对重合载体返回独立分类。
/// @complexity 固定个底域运算，L 为最大分量位长，保守 O(L³) 位时间与 O(L) 幅值。
/// @thread_safety 输出只在本次独占的工作区内解释。短区与取消保留错误。
pub fn intersect_algebraic_carriers(
    work: &mut RadicalWorkspace<'_, '_, '_>,
    first: AlgebraicCarrier,
    second: AlgebraicCarrier,
) -> Result<AlgebraicPair> {
    for carrier in [first, second] {
        let norm = match carrier {
            AlgebraicCarrier::Line([a, b, _]) => {
                let aa = work.mul(a, a)?;
                let bb = work.mul(b, b)?;
                work.add(aa, bb)?
            }
            AlgebraicCarrier::Circle([_, _, rho]) => rho,
        };
        if work.sign(norm)? != Ordering::Greater {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
    }
    match (first, second) {
        (AlgebraicCarrier::Line(a), AlgebraicCarrier::Line(b)) => cartesian::line_line(work, a, b),
        (AlgebraicCarrier::Line(line), AlgebraicCarrier::Circle(circle))
        | (AlgebraicCarrier::Circle(circle), AlgebraicCarrier::Line(line)) => {
            cartesian::line_circle(work, line, circle)
        }
        (AlgebraicCarrier::Circle(a), AlgebraicCarrier::Circle(b)) => cartesian::circle_circle(work, a, b),
    }
}
