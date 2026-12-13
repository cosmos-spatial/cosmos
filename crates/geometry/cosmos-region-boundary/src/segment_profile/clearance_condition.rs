/// 比较同一组各目标最小裕量 min(dᵢ−sᵢ) 与零。每组至少一个成员。
/// 若各阈值相同，这也比较到该组全部支撑并集的距离与共同阈值。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearanceCondition {
    /// 至少一项严格小于。
    StrictlyLess,
    /// 至少一项小于或等于。
    AtMost,
    /// 没有严格小于，且至少一项等于。
    Equal,
    /// 至少一项严格小于，或全部严格大于。
    NotEqual,
    /// 所有项都大于或等于。
    AtLeast,
    /// 所有项都严格大于。
    StrictlyGreater,
}
