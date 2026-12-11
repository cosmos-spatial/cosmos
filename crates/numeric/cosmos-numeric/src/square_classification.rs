//! 规范有理值的完全平方分类；失败由外层 Result 保持。
/// 不携带输入或工作区借用的准确分类，不签发几何或所有权凭据。
pub enum SquareClassification {
    Square,
    NonSquare,
}
