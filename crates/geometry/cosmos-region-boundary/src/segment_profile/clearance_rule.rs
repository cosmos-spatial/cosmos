/// 对单个目标的真实净距下限。阈值取自原查询，规则按同一原序号传入。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearanceRule {
    /// 允许达到阈值，要求 d≥s。
    AtLeast,
    /// 排除恰好达到阈值的点，要求 d>s。
    StrictlyGreater,
}
