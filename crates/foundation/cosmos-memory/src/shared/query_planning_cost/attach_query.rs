//! 旧 attach 业务报价查询自身的编译期执行成本，不重算业务费用。

use cosmos_foundation::{Error, Result};
use super::{arithmetic::{frame, size}, leaves::{self, Leaves}};

#[derive(Clone, Copy)]
pub(super) struct Inputs {
    pub held: [(u64, Option<u64>); 7],
    pub children: [Option<u64>; 4],
}

/// 按真实表达式保留两个尺寸、五次Option/Result、成功整数、返回及传播Error。
/// 五个capacity均为无捕获函数项，语言保证ZST，具名计入已知零。
/// 固定项数下时间/辅助空间O(1)，只取完整类型尺寸，无T实例或共享状态。
pub(super) const fn inputs(leaf: &Leaves) -> Inputs {
    Inputs {
        held: [
            (2, size::<usize>()), (5, size::<Option<u64>>()),
            (5, size::<Result<u64>>()), (6, size::<u64>()),
            (5, Some(0)), (1, size::<Result<u64>>()), (1, size::<Error>()),
        ],
        children: [leaf.size, leaf.base_mul, leaf.base_add, leaf.ok_or_else],
    }
}

/// 最终真实聚合接缝；全部必需项先解包，未知或乘加溢出整体None。
/// 时间/辅助空间O(1)，无分配、回调、生命周期转移或并发写入。
pub(super) const fn aggregate(inputs: Inputs) -> Option<u64> {
    frame(&inputs.held, &inputs.children)
}

/// 返回shared_attach_control_cost查询自身的完整固定执行控制覆盖，单位字节。
///
/// 适用既有封闭u8/u32/u64元素域；执行帧只有整数及Option/Result，不持有T。
/// 所有完整尺寸、乘加、子链受检，任一未知或溢出返回None，不产生日志或Error。
/// 消费者须在const/inline const求值后读取；本值不含本辅助函数运行期求值帧、
/// attach业务费用、动态控制块、消费者父帧、机器栈/ABI/spill及平台内部成本。
/// 固定项数下时间/辅助空间O(1)，无分配、IO、回调、unsafe或共享可写状态。
pub const fn shared_attach_query_planning_control_cost() -> Option<u64> {
    aggregate(inputs(&leaves::compute()))
}
