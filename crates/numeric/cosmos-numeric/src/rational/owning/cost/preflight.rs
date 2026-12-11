//! owning 创建前对布局与业务报价查询执行链的静态支持投影。

use cosmos_foundation::{checked_u64_binary_control_cost, error_new_control_cost};
use cosmos_memory::LoanBuffer;
use cosmos_runtime::resource_entry_static_control_cost;
use crate::cost::arithmetic::{frame, size};
use super::{frames, query};

/// 严格组合三个完整支持门槛、三个已有父与七条直接执行来源。
/// required 的已知数值不重复计费；任何 None 或节点父子和溢出均返回 None。
/// held 依次为布局、查询、combine 父；called 依次为 C_N、QM、Krt、QR、QV、
/// 受检加法和 Error::new。各节点复用真实 frame，非主导失败也不能被最大值隐藏。
/// 时间、额外空间 O(1)，只用于 const 求值；不分配、借用、修改共享状态或签发权限。
const fn project(
    required: [Option<u64>; 3],
    held: [Option<u64>; 3],
    called: [Option<u64>; 7],
) -> Option<u64> {
    let combine = frame(&[(1, held[2])], &[called[5], called[6]]);
    let layout = frame(&[(1, held[0])], &[called[0]]);
    let query = frame(&[(1, held[1])], &[
        called[1], called[2], called[3], called[4], combine, called[5], called[6],
    ]);
    frame(&[(0, required[0]), (0, required[1]), (0, required[2])], &[layout, query])
}

/// 布局形成与 owning 业务费用查询执行链的完整静态源码对象控制上界。
///
/// 前件：消费者在 const/inline const 中求值，业务元素固定为 u32。真实旧
/// all_held、static_support 和完整 LoanBuffer 尺寸分别作为严格门槛；既有
/// 十四父、九辅助、完整 Loan 七字段及八来源不能因本次投影而省略。
/// 三父直接复用原 frames；QR 仍由原 source_terms 绑定同一真实 QM，Runtime
/// 来源使用与原查询共用 compute 的静态入口。任一必需项未知、尺寸或逐节点
/// 受检组合不可表示均返回 None，不形成 Error、部分报价或零回退。
/// Some 仅覆盖 normalization_layouts 与 rational_owning_control_cost 的执行；
/// 不是业务 C_O、预算准入或完整 E0，也不保证某次容量及运行期报价成功。
/// 不覆盖运行期执行本报价的辅助帧、消费者长期对象、动态块或机器栈/ABI/spill。
/// 时间、额外空间 O(1)，无分配、IO、取消观察、共享写、生命周期转移或 unsafe；
/// 不建立 ledger、Loan、owner、认证或发布资格，可独立 const 求值。
pub(in crate::rational::owning) const fn rational_owning_creation_preflight_control_cost() -> Option<u64> {
    let sources = query::source_terms();
    project(
        [query::all_held(), query::static_support(), size::<LoanBuffer<'static, u32>>()],
        [frames::held()[0], frames::query(), frames::combine()],
        [sources[0], sources[5], resource_entry_static_control_cost::<u32>(), sources[6], sources[7],
            checked_u64_binary_control_cost(), error_new_control_cost()],
    )
}

#[cfg(test)]
mod contract;
