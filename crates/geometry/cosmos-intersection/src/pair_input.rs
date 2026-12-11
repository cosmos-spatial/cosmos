//! 单对查询的输入。每个片段独立给出实际载体。
use crate::{ArcDirection, LineCircleInput, PointInput, RationalCircleInput, RationalLineInput};

/// 同单位、坐标系和平面方向的基本闭片段。四点各自须满足共享二次域，
/// 可分别处于不同二次域。执行入口核实端点与各自真实载体的关联和非退化性。
#[derive(Clone, Copy)]
pub enum PrimitiveFragment<'a, 'n, 'd> {
    /// 合法直线上的非零闭线段，端点次序不影响支撑。
    Segment {
        line: RationalLineInput<'a, 'n, 'd>,
        endpoints: [PointInput<'a, 'n, 'd>; 2],
    },
    /// 从第一端点沿指定方向首次到达第二端点的闭弧，端点须互异。
    Arc {
        circle: RationalCircleInput<'a, 'n, 'd>,
        endpoints: [PointInput<'a, 'n, 'd>; 2],
        direction: ArcDirection,
    },
}

pub(crate) fn line_circle<'a, 'n, 'd>(
    line: RationalLineInput<'a, 'n, 'd>,
    circle: RationalCircleInput<'a, 'n, 'd>,
) -> LineCircleInput<'a, 'n, 'd> {
    LineCircleInput {
        a: line.a,
        b: line.b,
        c: line.c,
        h: circle.h,
        k: circle.k,
        radius_squared: circle.radius_squared,
    }
}
