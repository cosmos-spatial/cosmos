use super::super::RegionPoint;

/// 最大闭圆弧，圆心为对应查询点，平方半径为同条记录的平方距离。
#[derive(Clone, Copy)]
pub enum NearestArc<'a> {
    /// 从起点沿逆时针首次到达终点的闭弧，包含两端。
    Arc { start: RegionPoint<'a>, end: RegionPoint<'a> },
    /// 完整圆周，无端点或任意切缝。
    Circle,
}
