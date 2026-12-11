//! Runtime two_buffer_control_cost 的查询执行描述 Q03B；业务 owner 仍在 Runtime。

use cosmos_foundation::{Error,Result,error_new_control_cost,checked_usize_to_u64_control_cost,
    checked_u64_binary_control_cost};
use super::arithmetic::{frame,size};

pub(super) struct Inputs {
    pub(super) error: Option<u64>,
    pub(super) base_to_u64: Option<u64>,
    pub(super) base_add: Option<u64>,
}

pub(super) const fn inputs() -> Inputs {
    Inputs { error: error_new_control_cost(), base_to_u64: checked_usize_to_u64_control_cost(),
        base_add: checked_u64_binary_control_cost() }
}

/// 保留 17 个具名 u64、四层表达式、两个完整 Result 和 Error。
/// 无捕获 capacity_error 是函数项 ZST，不改成函数指针槽；size/add/times
/// 子链全部必需。未知或溢出即 None；时间/空间 O(1)，无分配或共享状态。
pub(super) const fn compute(leaf: &Inputs) -> Option<u64> {
    let capacity_error = frame(&[(1,size::<Error>())],&[leaf.error]);
    let ok_or_else = frame(&[(1,size::<Option<u64>>()),(1,size::<Result<u64>>()),
        (1,size::<Error>())],&[capacity_error]);
    let query_size = frame(&[(1,size::<usize>()),(1,size::<Option<u64>>()),
        (1,size::<Result<u64>>()),(1,size::<Error>())],&[size::<usize>(),leaf.base_to_u64,ok_or_else]);
    let add_or_times = frame(&[(2,size::<u64>()),(1,size::<Option<u64>>()),
        (1,size::<Result<u64>>()),(1,size::<Error>())],&[leaf.base_add,ok_or_else]);
    let allocation_control_size = frame(&[(1,size::<usize>()),(1,size::<usize>())],&[]);
    frame(&[(17,size::<u64>()),(4,size::<u64>()),(2,size::<Result<u64>>()),(1,size::<Error>())],
        &[query_size,add_or_times,allocation_control_size])
}

/// 返回具名 E03B 业务费用查询自身的 Q03B；不是 E03B 返回值。
/// 描述 Runtime/budgeted/cost.rs::two_buffer_control_cost，业务函数或 sealed
/// 元素域变化时须同步复审这里及 Index 聚合；不引入 Runtime 生产依赖。
/// 必需项未知或溢出则 None；O(1) 时间/空间，无分配、生命周期或并发前件。
/// 消费者须 const 求值；不含报价求值辅助帧、机器栈/ABI/spill 或平台成本。
pub const fn two_buffer_query_control_cost() -> Option<u64> {
    const { compute(&inputs()) }
}
