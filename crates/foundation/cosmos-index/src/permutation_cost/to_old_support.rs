use crate::u64_cost::{domain,leaves};
use super::read;

/// 新到旧读取的最小具名const费用；完整Leaves及Domain四字段先全部成功。
/// 未知/溢出返回None，无部分记录；K无trait/static界，O(1)，无申请或共享写。
/// 仅const消费者使用；运行报价辅助帧不含在结果内，不签发位置或图资格。
pub const fn permutation_to_old_control_cost<K>() -> Option<u64> {
    let leaf = take_cost!(leaves::compute());
    let domains = take_cost!(domain::compute::<K>(&leaf));
    read::to_old::<K>(&leaf,domains.resolve,domains.position)
}