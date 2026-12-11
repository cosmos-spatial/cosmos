use cosmos_foundation::Result;
use cosmos_graph_schema::SourceTreeLayout;
use cosmos_memory::{BufferLayout, bitmap_storage_bytes};
use super::checked::{to_u64, add64};

pub(super) type Plan = (SourceTreeLayout, BufferLayout<u8>);

/// 从唯一07A布局规划完整父位及源位，不复制节点公式或缓存第二套长度。
/// n=0时N/父数/位数均0；转换和加法不可表示返回容量错误。时间/空间O(1)，
/// 精确整数，无申请、回调或共享写；规划不授予预算或结构资格。
pub(super) fn plan(n: u64) -> Result<Plan> {
    let requested = SourceTreeLayout::new(n);
    let layout = requested?;
    let layout_ref = &layout;
    let count = layout_ref.node_count();
    let mut numeric = to_u64(count);
    let nodes = numeric?;
    let mut parents = 0;
    let nonempty = nodes != 0;
    if nonempty { parents = nodes - 1; }
    numeric = add64(parents, n);
    let bits = numeric?;
    let byte_result = bitmap_storage_bytes(bits);
    let bytes = byte_result?;
    numeric = to_u64(bytes);
    let capacity8 = numeric?;
    let requested8 = BufferLayout::for_capacity(capacity8);
    let scratch_layout = requested8?;
    let assembled = (layout, scratch_layout);
    Ok(assembled)
}
