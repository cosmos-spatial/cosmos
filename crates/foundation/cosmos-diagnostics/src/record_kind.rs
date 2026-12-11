/// 共享固定记录机制的有限成功分类。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordKind {
    Detailed,
    Truncated,
    Simplified,
}
