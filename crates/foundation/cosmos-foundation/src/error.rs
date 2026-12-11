use crate::{ErrorCode, ErrorStage};

/// 不含字符串或拥有资源的错误值。
///
/// `stage` 缺省表示未取得阶段；`input_index` 缺省表示未取得或不适用原始输入索引。
/// 复制、比较和销毁只操作固定大小字段，无分配、IO、回调或共享可变状态。
/// 不提供伪成功的默认值，也不承诺 `Option` 或本值的固定布局。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub code: ErrorCode,
    pub stage: Option<ErrorStage>,
    pub input_index: Option<u64>,
}

impl Error {
    /// 从明确错误分类建立缺省上下文值，两个可选字段均为 `None`。
    ///
    /// 时间、额外空间均为 O(1)，无外部生命周期或并发前件。
    pub fn new(code: ErrorCode) -> Self {
        Self { code, stage: None, input_index: None }
    }
}
