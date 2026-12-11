/// 自持有限整数事实；真实零、未取得和不适用分别表示。
///
/// 不含资源、借用或外部文本，按值使用为 O(1)，不保留跨调用共享状态。
#[derive(Debug, Eq, PartialEq)]
pub enum NumberFact {
    Known(u64),
    Unavailable,
    NotApplicable,
}
