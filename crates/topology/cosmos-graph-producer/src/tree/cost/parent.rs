use super::{frames as h, arithmetic::sum};

/// 非递归父链保守求和；任何新帧未知或和不可表示均拒绝报价。
pub(super) const fn complete_parent<K>() -> Option<u64> {
    sum(&[(1,h::build::<K>()),(1,h::emit_loop()),(1,h::emit_step()),(1,h::word()),(1,h::query())])
}
