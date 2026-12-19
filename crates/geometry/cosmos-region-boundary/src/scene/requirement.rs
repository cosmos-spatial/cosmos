/// 一个静态条件。净距与包覆余量单位为整纳米。不同条件独立报告。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneRequirement {
    /// 两份非空材料间的最小距离至少为给定值。零下限恒成立。
    Clearance(u64),
    /// 禁止所有公共点，包括孤立接触。
    Disjoint,
    /// 禁止共同开面，允许仅在边界接触。
    NoCommonInterior,
    /// 第一件覆盖第二件。正余量还要求非空两件的真边界距离不小于给定值。
    Covers(u64),
    /// 第二件非空且全部在第一件的开内部。
    ContainsInInterior,
}
