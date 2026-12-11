/// 两个已检闭区域的普通交所含的最高维。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegionIntersectionDimension {
    /// 空交。
    Empty,
    /// 非空有限点集。
    Point,
    /// 包含非零解析曲段，可能同时有孤立点。
    Curve,
    /// 含非空二维开集。
    Area,
}
