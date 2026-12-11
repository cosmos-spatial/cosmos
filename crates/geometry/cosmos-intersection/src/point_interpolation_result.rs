use crate::ExactPoint;

/// 两个合法点的有理参数仿射内分结果。
pub enum PointInterpolation<'o> {
    /// 在当前点域内的精确点值。
    InDomain(ExactPoint<'o>),
    /// 内部比例下两个非有理点的二次域不同，结果为四次域点。
    OutsideDomain,
}
