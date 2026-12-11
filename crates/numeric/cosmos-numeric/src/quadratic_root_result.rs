use crate::RationalRef;

/// 指定实二次域的主平方根分类。
pub enum QuadraticRoot<'o> {
    /// 精确的非负实根 r+s√d。视图仅借调用方输出。
    InField {
        rational: RationalRef<'o, 'o>,
        radical: RationalRef<'o, 'o>,
    },
    /// 输入实值严格为负。
    NoRealRoot,
    /// 实主根存在，但不属于指定域。
    OutsideField,
}
