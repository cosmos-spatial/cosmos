use cosmos_foundation::Result;
use cosmos_graph_schema::{SourceTreeLayout, OwnedSourceTreeLayout};
use cosmos_memory::{BufferLayout, bitmap_storage_bytes};
use super::super::checked::{to_u64, add64};
pub(super) type OwnedPlan = (SourceTreeLayout, OwnedSourceTreeLayout, BufferLayout<u8>);

/// 由同一n规划临时、最终及完整父/源位图；无第二持久数量权威。
/// n=0最终仍有头；转换/加法/字节不可表示为容量错误。O(1)，无申请或共享写。
pub(super) fn plan(n: u64) -> Result<OwnedPlan> {
    let requested_tree = SourceTreeLayout::new(n);
    let temporary = requested_tree?;
    let requested_final = OwnedSourceTreeLayout::new(n);
    let final_layout = requested_final?;
    let temporary_ref = &temporary;
    let count = temporary_ref.node_count();
    let mut numeric = to_u64(count);
    let nodes = numeric?;
    let mut parents = 0;
    let nonempty = nodes != 0;
    if nonempty { parents = nodes - 1; }
    numeric = add64(parents, n);
    let bits = numeric?;
    let counted = bitmap_storage_bytes(bits);
    let bytes = counted?;
    numeric = to_u64(bytes);
    let capacity8 = numeric?;
    let requested8 = BufferLayout::for_capacity(capacity8);
    let scratch = requested8?;
    let assembled = (temporary, final_layout, scratch);
    Ok(assembled)
}
