//! 同一坐标合同内的有理直线和正半径平方圆输入。
use cosmos_numeric::RationalRef;

/// Ax+By+C=0 与 (x−h)²+(y−k)²=ρ 的规范有理借用输入。
/// 执行入口检查 (A,B)≠(0,0)、ρ>0 与 H 位前件；输入不构成几何身份。
/// 各数只读可别名，须采用相同单位、坐标系和平面方向；不隐式量化网格。
pub struct LineCircleInput<'a, 'n, 'd> {
    pub a: &'a RationalRef<'n, 'd>,
    pub b: &'a RationalRef<'n, 'd>,
    pub c: &'a RationalRef<'n, 'd>,
    pub h: &'a RationalRef<'n, 'd>,
    pub k: &'a RationalRef<'n, 'd>,
    pub radius_squared: &'a RationalRef<'n, 'd>,
}
