//! 仅供本具名共享查询const报价的真实受检聚合，不建立运行期费用框架。

use super::inputs::Inputs;

/// 全部父项先解包才乘、加，全部子项先解包才取max，最后受检父加子。
/// 任何None（包括0×None、非主导子链）或乘加溢出整体返回None，不产生部分报价。
/// 固定项数下时间/辅助空间O(1)，精确u64，无分配、回调或生命周期/并发写入。
pub(super) const fn aggregate(inputs: Inputs) -> Option<u64> {
    let mut held = 0_u64;
    let mut index = 0_usize;
    while index < inputs.held.len() {
        let value = match inputs.held[index].1 { Some(value) => value, None => return None };
        let product = match inputs.held[index].0.checked_mul(value) {
            Some(value) => value, None => return None,
        };
        held = match held.checked_add(product) { Some(value) => value, None => return None };
        index += 1;
    }
    let mut peak = 0_u64;
    index = 0;
    while index < inputs.children.len() {
        let value = match inputs.children[index] { Some(value) => value, None => return None };
        if value > peak { peak = value; }
        index += 1;
    }
    held.checked_add(peak)
}
