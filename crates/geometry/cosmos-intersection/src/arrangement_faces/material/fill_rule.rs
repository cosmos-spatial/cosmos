/// 有向闭轮廓的显式选面规则。无界面的绕数为 0。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FillRule {
    /// 选择绕数为奇数的面，包括负奇数。
    EvenOdd,
    /// 选择绕数非零的面，包括负绕数。
    NonZero,
}
