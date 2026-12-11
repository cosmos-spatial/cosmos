//! 两个闭支撑共用一个真实有理载体；输入本身不授予端点资格。
use crate::{ArcDirection, PointInput};
use cosmos_numeric::RationalRef;

/// Ax+By+C=0；执行时检查 (A,B)≠(0,0) 和 H 位前件。
/// 同一调用内单位、坐标系和平面方向相同，系数只读可别名。
#[derive(Clone, Copy)]
pub struct RationalLineInput<'a, 'n, 'd> {
    pub a: &'a RationalRef<'n, 'd>,
    pub b: &'a RationalRef<'n, 'd>,
    pub c: &'a RationalRef<'n, 'd>,
}

/// (x−h)²+(y−k)²=ρ；执行时检查 ρ>0 和 H 位前件。
/// 借用真实圆心和半径平方，不以两端点猜测载体。
#[derive(Clone, Copy)]
pub struct RationalCircleInput<'a, 'n, 'd> {
    pub h: &'a RationalRef<'n, 'd>,
    pub k: &'a RationalRef<'n, 'd>,
    pub radius_squared: &'a RationalRef<'n, 'd>,
}

/// 两个非零闭线段，first/second 各为起终端点；次序不影响支撑。
/// 入口检查四点域、同线关联及每对端点不同，不要求不同点共享二次域。
pub struct SameLineSegmentsInput<'a, 'n, 'd> {
    pub line: RationalLineInput<'a, 'n, 'd>,
    pub first: [PointInput<'a, 'n, 'd>; 2],
    pub second: [PointInput<'a, 'n, 'd>; 2],
}

/// 两个首次沿指定方向抵达终点的非整圆闭弧，每对起终端点须不同。
/// 同端点输入不代表整圆；入口检查四点域及真实同圆关联。
pub struct SameCircleArcsInput<'a, 'n, 'd> {
    pub circle: RationalCircleInput<'a, 'n, 'd>,
    pub first: [PointInput<'a, 'n, 'd>; 2],
    pub first_direction: ArcDirection,
    pub second: [PointInput<'a, 'n, 'd>; 2],
    pub second_direction: ArcDirection,
}
