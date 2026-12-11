use cosmos_index::Position;
use super::SourceTreeNodePosition;

/// 已检节点的精确叶/分支读取结果，无新增凭据或签发入口。
///
/// 叶位置借原始 Source，可在完整消费本枚举后独立于树保留；Source及
/// 键输入仍须存活。孩子位置绑定本次读取的实际树。公开变体可组合，但
/// 任意组合不被构造/认证入口接受。O(1) 空间，无动态存储或共享写。
pub enum SourceTreeNodeKind<'t, 's, 'i, 'l, K> {
    Leaf { source: Position<'s, K> },
    Branch {
        left: SourceTreeNodePosition<'t, 's, 'i, 'l, K>,
        right: SourceTreeNodePosition<'t, 's, 'i, 'l, K>,
    },
}
