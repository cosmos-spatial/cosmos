/// 一个精确点到单个闭支撑的全部最近足点类型。起止按原方向解释。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClearanceFootKind {
    /// 目标为点，足点为该点。
    Point,
    /// 唯一足点为原片段起点。
    Start,
    /// 唯一足点为原片段终点。
    End,
    /// 正交投影落在直段内部。
    SegmentInterior,
    /// 从圆心指向查询点的射线与圆周交于唯一足点，普通弧时该点位于弧内。
    Radial,
    /// 只有原始圆弧两端同时达到最小距离。
    BothEndpoints,
    /// 查询点恰为圆心，整条弧或整条圆周都是最近足点。
    WholeSupport,
}
