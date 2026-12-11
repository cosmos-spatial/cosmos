use crate::DirectedGraphSource;

/// 固定真实图来源上的全量顶点u64只读旁列，初次关联不认证先前生产历史。
///
/// values长度始终等于source顶点域长度；任意u64（含0/MAX）均为原值。
/// 分别保活来源、来源端点和属性输入，不要求其借用寿命相同；无复制、默认、
/// 重绑、可写导出或Checker资格。字段仅本私有组件可见，无共享可写状态。
pub struct VertexU64PropertyView<'s, 'i, 'v> {
    pub(super) source: &'s DirectedGraphSource<'i>,
    pub(super) values: &'v [u64],
}

/// 固定真实图来源上的显式部分顶点u64只读旁列。
///
/// present和values长度均等于顶点域长度；标记0为None、1为Some原值，
/// Some(0)/Some(MAX)均合法。缺省槽仍实际占用values容量，不代表删除实体。
/// 来源、端点、标记和值均由各自借用保活；无重绑、可写、复制或认证出口。
pub struct PartialVertexU64PropertyView<'s, 'i, 'm, 'v> {
    pub(super) source: &'s DirectedGraphSource<'i>,
    pub(super) present: &'m [u8],
    pub(super) values: &'v [u64],
}
