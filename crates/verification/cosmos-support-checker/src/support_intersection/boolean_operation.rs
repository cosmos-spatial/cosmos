/// 一维正则运算的选择。结果保留选中非零曲段的闭包。
#[derive(Clone, Copy)]
pub enum SupportBooleanOperation {
    Union,
    Intersection,
    Difference,
    SymmetricDifference,
}
