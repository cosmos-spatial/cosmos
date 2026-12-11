//! 当前形成过程的实际存储；无 Drop 或共享可变状态。

/// 独占缓冲上的逻辑游标；提交后保持 used <= limit <= output.len()。
pub(crate) struct Cursor<'a> {
    pub output: &'a mut [u8],
    pub used: usize,
    pub limit: usize,
}

/// 单一完整行暂存；只重置逻辑长度，不按值返回数组。
pub(crate) struct Line {
    pub bytes: [u8; 128],
    pub used: usize,
}

/// 穷尽静态映射结果；不接受外部文本或运行期初始化。
pub(crate) struct EnumText {
    pub chinese: &'static [u8],
    pub qualified: &'static [u8],
}
