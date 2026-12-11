use crate::DirectedGraphSource;

/// 全量 E→V 引用；值片各项属于同一真实 Source 的顶点域。
/// 分别借住 Source、端点输入和完整已初始化列；不签发历史或发布资格。
pub struct EdgeVertexReferenceView<'s, 'i, 'v> {
    pub(super) source: &'s DirectedGraphSource<'i>,
    pub(super) values: &'v [u64],
}

/// 部分 V→E 引用；标记0为None，1为Some，None的已初始化载荷不解释。
/// 完整两列分别借用，空域及全None仍保持Source真实双域身份，无写入口。
pub struct PartialVertexEdgeReferenceView<'s, 'i, 'm, 'v> {
    pub(super) source: &'s DirectedGraphSource<'i>,
    pub(super) present: &'m [u8],
    pub(super) values: &'v [u64],
}
