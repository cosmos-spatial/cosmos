use super::{AlgebraicArc, AlgebraicSegment};

/// 边界材料位于遍历方向左侧。端点均包含在对应闭曲段中。
#[derive(Clone, Copy)]
#[non_exhaustive]
pub enum AlgebraicBoundaryPiece {
    /// 具有精确载线与两个有序端点的非零线段。
    Segment(AlgebraicSegment),
    /// 带半径、圆心与给定方向的非零解析圆弧。
    Arc(AlgebraicArc),
    /// 此片段的完整精确参数由区域的带生命周期曲段视图读取。
    Expanded,
}
