/// 本轮指定位的标记结果，不携带遍历或结构正确性结论。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MarkOutcome {
    /// 该位由零变为一。
    FirstMarked,
    /// 该位此前已成功标记。
    AlreadyMarked,
}
