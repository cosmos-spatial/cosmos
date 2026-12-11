use crate::{RecordKind, FormationFailure};

/// 只在完整成功后借出初始化的有效前缀；失败缓冲不能作为记录输出。
/// 返回借用只依赖输出缓冲，不借住事实对象。
#[derive(Debug, Eq, PartialEq)]
pub enum FormOutcome<'b> {
    SuppressedCancellation,
    Formed { bytes: &'b [u8], kind: RecordKind },
    NotFormed { detailed: FormationFailure, simplified: FormationFailure },
}
