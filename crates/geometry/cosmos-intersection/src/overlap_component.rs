//! 最大连通分量的几何类别；非零支撑的描述不能从库外组装。
use crate::{OverlapArc, OverlapSegment, PointInput};

/// 普通闭支撑交保留孤立点；线段非零，弧为 CCW 单次非整圆闭弧。
/// 枚举位置和分量枚举次序均不构成几何排序合同。
/// 只有执行入口返回的整个 OverlapComponents 承载实际检查结论；
/// 消费者单独组装的枚举（包括 Point）不证明端点或分量资格。
pub enum OverlapComponent<'a, 'n, 'd> {
    Point(PointInput<'a, 'n, 'd>),
    Segment(OverlapSegment<'a, 'n, 'd>),
    Arc(OverlapArc<'a, 'n, 'd>),
}
