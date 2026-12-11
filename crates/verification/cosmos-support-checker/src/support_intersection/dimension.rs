/// 两份已发布一维规范支撑的普通交最高维。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SupportIntersectionDimension {
    /// 交集为空。
    Empty,
    /// 交集只含一个或多个孤立点。
    PointsOnly,
    /// 交集含至少一段非零直线段或解析圆弧。
    Curve,
}
