//! 共用规划叶的单一表达式；属性规划与schema投影使用同一实际类型和函数。

use cosmos_foundation::{Error, Result};
use super::leaves::Leaves;

pub(crate) struct PlanningCosts {
    pub slice_len: u64, pub size_of_u64: u64, pub base_add: u64, pub base_mul: u64,
    pub base_sub: u64, pub ok_or: u64, pub query: u64,
}

/// 等义保留原属性规划七项；仅const求值，任一受检项失败均返回None。
/// O(1)、无分配或共享状态；完整ok_or保留匹配u64及Result/Error，不用
/// 最终最大值省略较小子链。query只供原查询使用，不是新scalar支持项。
pub(crate) const fn compute(leaf: &Leaves) -> Option<PlanningCosts> {
    let slice_len = total!(bytes!(&[u64]),bytes!(usize));
    let size_of_u64 = bytes!(usize);
    // 实际checked_add/mul/sub都是两个u64到Option<u64>，无局部，原生子帧同尺寸。
    let base_add = leaf.base_add;
    let base_mul = leaf.base_add;
    let base_sub = leaf.base_add;
    let ok_or = total!(bytes!(Option<u64>),bytes!(Error),bytes!(u64),bytes!(Result<u64>),bytes!(Error));
    let query = total!(bytes!(Option<u64>),bytes!(u64),bytes!(Result<u64>),bytes!(Error),leaf.error);
    Some(PlanningCosts { slice_len,size_of_u64,base_add,base_mul,base_sub,ok_or,query })
}
