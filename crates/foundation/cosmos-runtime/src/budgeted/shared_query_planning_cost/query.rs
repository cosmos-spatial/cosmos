//! 外部Q03B与两个Memory查询执行报价的唯一组合入口。

use cosmos_memory::{shared_attach_query_planning_control_cost, shared_query_planning_control_cost};
use super::{aggregate::aggregate, inputs::inputs};

/// 返回shared_result_control_cost查询自身的完整固定执行控制覆盖，单位字节。
///
/// 适用既有封闭u8/u32/u64域，执行帧不持有T值。two_buffer_query必须来自当前
/// 元素类型真实E03B查询执行报价，不能使用E03B业务值、任意数值或0代替。
/// 当前06D的u64来源为u64_schema_support_costs::<VertexKind,EdgeKind>()成功值的
/// two_buffer_cost_query字段；来源None必须原样传入。本接口不验证数值来源。
/// Runtime不依赖Index，不复制其旧查询执行公式；另两项直接取Memory单一来源。
/// Runtime size/sum与Memory旧共享查询的参数/局部/返回及checked/for调用结构相同，
/// 故Memory读取查询执行覆盖支配这两条子链；任一侧步骤变化须复审此结构映射。
/// 任一尺寸、必需子项或受检乘加未知/溢出即None，即使该子项不主导max。
/// 消费者须const/inline const求值；不含本辅助函数运行期求值帧、E03D业务值、
/// 动态控制块、输入借用、消费者完整父帧、机器栈/ABI/spill及平台内部成本。
/// 固定项数下时间/辅助空间O(1)，无分配、IO、回调、unsafe、Error、日志或共享写状态。
pub const fn shared_result_query_planning_control_cost(two_buffer_query: Option<u64>) -> Option<u64> {
    aggregate(inputs(
        two_buffer_query,
        shared_attach_query_planning_control_cost(),
        shared_query_planning_control_cost(),
    ))
}
