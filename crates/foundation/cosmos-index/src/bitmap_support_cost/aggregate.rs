//! 六字段真实聚合：先解包每个Option，layout才取max，不吞掉非主导未知。

use super::{inputs::Inputs,record::U8BitmapCheckSupportCosts};

/// 全部选项成功后才形成按值完整记录；任一未知即None。
/// O(1)时间/辅助空间，无分配、回调、共享状态、owner或权限变化。
pub(super) const fn compute(inputs: Inputs) -> Option<U8BitmapCheckSupportCosts> {
    let bytes = take_cost!(inputs.bitmap[0]);
    let prepare = take_cost!(inputs.bitmap[1]);
    let reset = take_cost!(inputs.bitmap[2]);
    let mark = take_cost!(inputs.bitmap[3]);
    let for_capacity = take_cost!(inputs.layout[0]);
    let allocation_bytes = take_cost!(inputs.layout[1]);
    let layout = if for_capacity > allocation_bytes { for_capacity } else { allocation_bytes };
    let two_buffer_cost_query = take_cost!(inputs.two_buffer_cost_query);
    Some(U8BitmapCheckSupportCosts { bytes,prepare,reset,mark,layout,two_buffer_cost_query })
}
