use cosmos_foundation::{Error, ErrorCode, Result};
use crate::u64_cost::{layout, leaves, loan, old_query, prefix_cost, source};
use super::{algorithm, planning};

/// 返回一般关系具名消费者的 C05C1，覆盖算法及规划子调用的串行最大链。
///
/// 仅覆盖任务§9的实际接口与保留槽；不含外层同时存活的 H_plan/H_run、
/// 账目/owner 的 E03B、共享入口 C03E、输入借用或完整动态容量。这些须由
/// 消费者受检组成 `2E03B+C03E+C05C1+C_outer`，平台栈/spill另核。
/// 每条完整子链先受检，再取最大；任何不可表示都返回空上下文表示容量错误。
/// 泛型 inline const 计算，运行期 O(1)/O(1)，无分配、回调、IO、共享写或
/// Runtime生产依赖，不签发业务来源、结构Checker或完整平台资源资格。
pub fn relation_control_cost<S, T>() -> Result<u64> {
    let value = const { compute::<S,T>() };
    match value {
        Some(bytes) => Ok(bytes),
        None => Err(Error::new(ErrorCode::RepresentationCapacityExceeded)),
    }
}

pub(super) const fn compute<S, T>() -> Option<u64> {
    let leaf = take_cost!(leaves::compute());
    let loan = take_cost!(loan::compute::<u64>());
    let source = take_cost!(source::compute::<S>(&leaf));
    let target = take_cost!(source::compute::<T>(&leaf));
    let plan = take_cost!(planning::compute(&leaf));
    let relation = take_cost!(algorithm::compute::<S,T>(&leaf,&source,&target,plan.slice_len));
    let prefix = take_cost!(prefix_cost(&leaf,&loan));
    let layout = take_cost!(layout::compute::<u64>());
    let allocation_query = take_cost!(layout::allocation_query::<u64>());
    let old_query = take_cost!(old_query::compute());
    Some(largest!(prefix,relation.check,relation.len,relation.target_count,relation.target_at,relation.check_domains,relation.total_target_count,
        source.domain_new,target.domain_new,source.domain_position,target.domain_resolve,
        layout,allocation_query,plan.slice_len,plan.size_of_u64,leaf.base_to_u64,
        plan.base_add,plan.base_mul,plan.base_sub,plan.ok_or,old_query,plan.query,leaf.error))
}
