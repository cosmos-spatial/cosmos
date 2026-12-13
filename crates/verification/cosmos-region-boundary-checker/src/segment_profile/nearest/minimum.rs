//! 单对标量只在本次批查询中比较。保留原目标，不把参照位置当成完整最近集。

use super::{check::Sample, super::ClearanceSupport};

#[derive(Clone, Copy)]
pub(super) enum Minimum {
    /// 非静止源上有已核验等号分量，包括不能用有理数表达的交点。
    Contact,
    /// 同一源令全部分母相同。非静止时严格正距，静止时包含零距。
    At { q: i128, point: Sample, target: ClearanceSupport },
}
