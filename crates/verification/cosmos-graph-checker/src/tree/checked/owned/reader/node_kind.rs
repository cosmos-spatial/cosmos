use cosmos_index::Position;
use super::super::OwnedSourceTreeNodePosition;
/// 叶位置借当前Reader的新Source；分支位置均绑定同一实际Reader。
pub enum OwnedSourceTreeNodeKind<'t, 'r, K> {
    Leaf { source: Position<'t, K> },
    Branch { left: OwnedSourceTreeNodePosition<'t, 'r, K>, right: OwnedSourceTreeNodePosition<'t, 'r, K> },
}
