use cosmos_foundation::Result;
use cosmos_graph_checker::{CheckedSourceTree, SourceTreeNodeKind};
use cosmos_index::U64KeySource;
use super::ReadProbe;

/// 已存在Checked上的具名O(1)读取宿主；叶以外层真实Source核位后取键。
///
/// Source/Checked/ledger/输入与Frozen容量由外层持续持有计量。分支只返
/// 本树孩子下标，不声称核验外Source。无申请、回收、seal、日志、断言、
/// 递归或共享写；外Source不符沿原Source.read返回ContractMismatch。
pub fn read_probe<K>(checked:&CheckedSourceTree<'_,'_,'_,K>,
    leaf_lookup_source:&U64KeySource<'_,K>,node:usize) -> Result<ReadProbe> {
    let positioned = checked.node_position(node);
    let position = positioned?;
    let read = checked.read_node(position);
    let kind = read?;
    let assembled;
    match kind {
        SourceTreeNodeKind::Leaf { source: source_position } => {
            let numeric = leaf_lookup_source.read(source_position);
            let key = numeric?;
            assembled = ReadProbe::Leaf { key };
        }
        SourceTreeNodeKind::Branch { left, right } => {
            let left_index = left.index();
            let right_index = right.index();
            assembled = ReadProbe::Branch { left: left_index, right: right_index };
        }
    }
    Ok(assembled)
}
