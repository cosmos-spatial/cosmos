use crate::ExactPoint;

/// 指定比例点在当前点表示域内的精确判断。
pub enum ArcRatioDomain<'o> {
    /// 唯一的准确坐标，只借调用方输出。
    InDomain(ExactPoint<'o>),
    /// 中点定理或经回核的两轴低次覆盖和完整配对已排除域内点。
    OutsideDomain,
}
