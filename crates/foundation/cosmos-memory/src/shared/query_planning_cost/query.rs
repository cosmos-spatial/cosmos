//! 14项业务表的执行父帧及实际最终受检组合；不复制旧业务count公式。

use cosmos_foundation::{Error, Result};
use super::{arithmetic::{frame,size}, leaves, sum::{self,Pair}};

#[derive(Clone, Copy)]
pub(super) struct Inputs {
    pub held: [(u64,Option<u64>);9],
    pub children: [Option<u64>;2],
}

/// 构造旧查询完整A、全部P表达式/成功值/完整R及借用/返回/错误槽。
/// 无T值进入执行结构；仅使用真实完整类型尺寸，O(1)，const内无副作用。
pub(super) const fn inputs(size_cost: Option<u64>, sum_cost: Option<u64>) -> Inputs {
    type Terms = [Pair;14];
    Inputs {
        held: [(1,size::<Terms>()),(14,size::<Pair>()),(28,size::<u64>()),(14,size::<Result<u64>>()),
            (1,size::<&Terms>()),(1,size::<&[Pair]>()),(1,size::<Result<u64>>()),
            (1,size::<Result<u64>>()),(1,size::<Error>())],
        children: [size_cost,sum_cost],
    }
}

/// 真实最终路径：先核全部父项和子项，再受检父加子，不忽略非主导未知。
/// O(1)时间/辅助空间，无分配、回调或共享状态；失败不产生部分费用。
pub(super) const fn aggregate(inputs: Inputs) -> Option<u64> {
    frame(&inputs.held,&inputs.children)
}

/// 返回当前shared_query_control_cost查询本身的完整执行控制费用，单位字节。
///
/// 适用既有封闭u8/u32/u64元素域；执行结构不持有T值，故无泛型参数。
/// 任一完整尺寸、乘加或子链未知即None；不签发存储或准入，不重新计算旧
/// 查询返回的业务费用，不包含共享prepare/finish、消费者父帧或平台完整栈。
/// 消费者须在const/inline const中读取；Rust允许运行期调用const fn，
/// 此时本求值辅助帧不包含在返回费用内。固定项数下O(1)时间/辅助空间，
/// 无分配、回调、unsafe、生命周期转移或共享可写状态，全部整数精确。
pub const fn shared_query_planning_control_cost() -> Option<u64> {
    let leaf = leaves::compute();
    let sum = sum::compute(&leaf);
    aggregate(inputs(leaf.size,sum.total))
}
