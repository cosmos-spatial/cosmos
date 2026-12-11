//! 真实片段求交入口的只读输入；端点资格由执行入口核实。
use crate::{ArcDirection, LineCircleInput};
use cosmos_numeric::QuadraticRef;

/// 同一点的两枚受检标量；这份输入本身不证明共享二次域或载体关联。
/// 可借前序精确输出的受检视图，不要求有理端点，四点之间可以跨域。
#[derive(Clone, Copy)]
pub struct PointInput<'a, 'n, 'd> {
    pub x: &'a QuadraticRef<'a, 'n, 'd>,
    pub y: &'a QuadraticRef<'a, 'n, 'd>,
}

/// 同合同的闭线段与有向闭圆弧；两对端点分别须不同且位于自己的载体。
/// 数值域、关联和不同端点在筛选前检查；同端点弧不表示整圆。
pub struct SegmentArcInput<'a, 'n, 'd> {
    pub carriers: LineCircleInput<'a, 'n, 'd>,
    pub segment_start: PointInput<'a, 'n, 'd>,
    pub segment_end: PointInput<'a, 'n, 'd>,
    pub arc_start: PointInput<'a, 'n, 'd>,
    pub arc_end: PointInput<'a, 'n, 'd>,
    pub direction: ArcDirection,
}
