/// 入口指定的有序支撑运算，独立覆盖核对直接使用此值。
#[derive(Clone, Copy)]
pub(super) enum Operation {
    Intersection,
    Difference,
    SymmetricDifference,
}
