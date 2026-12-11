/// 一对有序run的剩余边界；不重复保存输出进度或来源长度。
pub(crate) struct MergeCursor {
    pub(crate) left: usize,
    pub(crate) left_end: usize,
    pub(crate) right: usize,
    pub(crate) right_end: usize,
}
