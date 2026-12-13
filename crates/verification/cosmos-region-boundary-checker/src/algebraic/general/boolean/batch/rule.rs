/// 已发布二维区域的开面覆盖规则。计入所有输入位置，重复借用也算多层。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegionCoverage {
    /// 至少被指定份数覆盖。阈值必须为正。
    AtLeast(usize),
    /// 恰好被指定份数覆盖。阈值必须为正。
    Exactly(usize),
    /// 被奇数份输入覆盖。
    Odd,
}
