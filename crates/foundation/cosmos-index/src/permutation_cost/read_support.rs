use crate::u64_cost::{domain, leaves};
use super::{read, PermutationReadSupportCosts};

/// 取得两条只读链的窄投影，不调用历史四owner或Property总价。
///
/// 先成功形成完整十一叶及Domain四字段，再形成两条共享公式；任何未知/
/// 溢出均None，无部分记录。K无trait/static界；时间/额外空间O(1)，无
/// 申请或共享写。具名生产消费者仅const使用；运行求值辅助帧未含报价。
pub const fn permutation_read_support_costs<K>() -> Option<PermutationReadSupportCosts> {
    let leaf = take_cost!(leaves::compute());
    let domains = take_cost!(domain::compute::<K>(&leaf));
    let check_domains = take_cost!(read::check_domains::<K>(leaf.error));
    let to_new = take_cost!(read::to_new::<K>(&leaf,domains.resolve,domains.position));
    Some(PermutationReadSupportCosts { check_domains, to_new })
}
