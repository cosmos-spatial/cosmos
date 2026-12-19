use core::cmp::Ordering;

/// 一份已发布投影中所选类别的最小宽度位置与判限次序。
/// 下标只对本次输入和查询类别有意义。结果本身不持有投影。
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ProjectionMinimum {
    /// 最早的原占用行号或内部间隙号，从零起，按参数递增。
    pub first_index: usize,
    /// 达到精确最小宽度的总处数，包含首项。
    pub tie_count: usize,
    /// 最小宽度与所给纳米限值的次序。
    pub order: Ordering,
}
